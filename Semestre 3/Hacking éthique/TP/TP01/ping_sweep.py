#!/usr/bin/env python3
"""
TP01 - Ping Sweep multithreadé
==============================

Balayage ping d'une IP précise, d'un sous-réseau ou de plusieurs
sous-réseaux (mode global), avec multithreading paramétrable,
fichier de sortie, et possibilité de pause / reprise.

Pour chaque hôte actif, le script relève : l'IP, le nom d'hôte
(résolution DNS inverse, désactivable avec --no-dns), la latence,
le TTL et une estimation de l'OS (d'après le TTL).

Exemples
--------
  # Une IP précise
  python3 ping_sweep.py --ip 192.168.1.1

  # Un sous-réseau
  python3 ping_sweep.py --subnet 192.168.1.0/24

  # Mode global : plusieurs sous-réseaux
  python3 ping_sweep.py --global 192.168.1.0/24 10.0.0.0/25

  # Vitesse (3 niveaux : lent, moyen, rapide) + fichier de sortie
  python3 ping_sweep.py --subnet 192.168.1.0/24 --vitesse rapide -o resultats.txt

  # Reprendre un scan interrompu (Ctrl+C pendant le scan)
  python3 ping_sweep.py --resume

Pendant le scan
---------------
  Entrée  : pause / reprendre
  Ctrl+C  : sauvegarder l'état et quitter (reprise avec --resume)
"""

import argparse
import ipaddress
import json
import os
import queue
import re
import signal
import socket
import subprocess
import sys
import threading
import time
from concurrent.futures import ThreadPoolExecutor
from datetime import datetime

# ---------------------------------------------------------------------------
# Configuration des 3 vitesses (multithreading paramétrable)
# ---------------------------------------------------------------------------
VITESSES = {
    "lent":   {"threads": 10,  "timeout": 2, "delai": 0.05},
    "moyen":  {"threads": 50,  "timeout": 1, "delai": 0.0},
    "rapide": {"threads": 200, "timeout": 1, "delai": 0.0},
}

FICHIER_ETAT_DEFAUT = "ping_sweep_etat.json"

# Événements de contrôle partagés entre les threads
pause_evt = threading.Event()   # positionné = scan en pause
stop_evt = threading.Event()    # positionné = arrêt + sauvegarde
lock = threading.Lock()


# ---------------------------------------------------------------------------
# Ping d'une adresse IP (via la commande système ping)
# Retourne un dict d'infos si l'hôte répond, None sinon.
# ---------------------------------------------------------------------------
def deviner_os(ttl):
    """Estimation de l'OS d'après le TTL observé dans la réponse ICMP."""
    if ttl is None:
        return "inconnu"
    if ttl <= 64:
        return "Linux/Unix"
    if ttl <= 128:
        return "Windows"
    return "Equipement reseau"


def ping(ip, timeout):
    if os.name == "nt":  # Windows
        cmd = ["ping", "-n", "1", "-w", str(timeout * 1000), ip]
    else:                # Linux / macOS
        cmd = ["ping", "-c", "1", "-W", str(timeout), ip]
    try:
        t0 = time.perf_counter()
        proc = subprocess.run(cmd, stdout=subprocess.PIPE,
                              stderr=subprocess.DEVNULL)
        latence_ms = (time.perf_counter() - t0) * 1000
    except FileNotFoundError:
        print("\n[!] La commande 'ping' est introuvable sur ce système.")
        stop_evt.set()
        return None
    if proc.returncode != 0:
        return None
    m = re.search(rb"ttl=(\d+)", proc.stdout, re.IGNORECASE)
    ttl = int(m.group(1)) if m else None
    return {"ip": ip, "latence_ms": round(latence_ms, 2), "ttl": ttl,
            "os": deviner_os(ttl), "nom": ""}


def resoudre_noms(hotes):
    """Résolution DNS inverse des hôtes actifs, en parallèle."""
    def res(h):
        if h.get("nom"):
            return
        try:
            h["nom"] = socket.gethostbyaddr(h["ip"])[0]
        except (socket.herror, socket.gaierror, OSError):
            h["nom"] = "-"
    with ThreadPoolExecutor(max_workers=min(50, max(1, len(hotes)))) as ex:
        list(ex.map(res, hotes))


# ---------------------------------------------------------------------------
# Thread de travail : dépile les IP, ping, enregistre les résultats
# ---------------------------------------------------------------------------
def worker(file_attente, resultats, compteur, cfg):
    while not stop_evt.is_set():
        # Attente tant que le scan est en pause
        while pause_evt.is_set() and not stop_evt.is_set():
            time.sleep(0.1)
        if stop_evt.is_set():
            return
        try:
            ip = file_attente.get(timeout=0.3)
        except queue.Empty:
            return
        info = ping(ip, cfg["timeout"])
        if cfg["delai"]:
            time.sleep(cfg["delai"])
        if info is not None:
            with lock:
                resultats.append(info)
                print(f"\r{' ' * 110}\r[+] {info['ip']:<15} | "
                      f"{info['latence_ms']:>8} ms | "
                      f"TTL {info['ttl'] or '?':>3} | {info['os']}")
        with lock:
            compteur[0] += 1
        file_attente.task_done()


# ---------------------------------------------------------------------------
# Thread d'écoute clavier : Entrée = pause / reprise
# ---------------------------------------------------------------------------
def ecoute_clavier():
    while not stop_evt.is_set():
        try:
            ligne = sys.stdin.readline()
        except (EOFError, OSError):
            return
        if not ligne or stop_evt.is_set():  # EOF ("") -> on arrête d'écouter
            return
        if pause_evt.is_set():
            pause_evt.clear()
            print("[*] Reprise du scan...")
        else:
            pause_evt.set()
            print("[*] Pause. (Entrée = reprendre, Ctrl+C = sauvegarder et quitter)")


# ---------------------------------------------------------------------------
# Sauvegarde / chargement de l'état pour la reprise
# ---------------------------------------------------------------------------
def sauvegarder_etat(fichier_etat, restantes, resultats, compteur, total, sortie, vitesse):
    etat = {
        "cibles_restantes": restantes,
        "hotes_actifs": sorted(resultats,
                               key=lambda h: ipaddress.ip_address(h["ip"])),
        "scannes": compteur[0],
        "total": total,
        "sortie": sortie,
        "vitesse": vitesse,
        "date": datetime.now().isoformat(timespec="seconds"),
    }
    with open(fichier_etat, "w") as f:
        json.dump(etat, f, indent=2)
    print(f"\n[*] État sauvegardé dans '{fichier_etat}' "
          f"({compteur[0]}/{total} scannés). Relancez avec : --resume")


def charger_etat(fichier_etat):
    with open(fichier_etat) as f:
        return json.load(f)


# ---------------------------------------------------------------------------
# Écriture du fichier de sortie
# ---------------------------------------------------------------------------
def ecrire_sortie(fichier_sortie, cibles_desc, hotes_actifs, mode_append=False):
    mode = "a" if mode_append else "w"
    tri = sorted(hotes_actifs, key=lambda h: ipaddress.ip_address(h["ip"]))
    with open(fichier_sortie, mode) as f:
        f.write(f"# Ping sweep - {datetime.now():%d/%m/%Y %H:%M:%S}\n")
        f.write(f"# Cibles : {cibles_desc}\n")
        f.write(f"# Hôtes actifs ({len(tri)}) :\n")
        f.write(f"# {'IP':<15} | {'Nom d hote':<32} | {'Latence':>9} | "
                f"{'TTL':>3} | OS probable\n")
        for h in tri:
            nom = (h.get("nom") or "-")[:32]
            lat = h["latence_ms"] if h["latence_ms"] is not None else "?"
            f.write(f"{h['ip']:<16} | {nom:<32} | "
                    f"{lat:>7} ms | "
                    f"{h['ttl'] if h['ttl'] is not None else '?':>3} | "
                    f"{h['os']}\n")
        f.write("\n")
    print(f"[*] Résultats écrits dans '{fichier_sortie}'")


# ---------------------------------------------------------------------------
# Construction de la liste des IP cibles
# ---------------------------------------------------------------------------
def construire_cibles(args):
    """Retourne (liste_d_ips, description) selon le mode choisi."""
    if args.ip:
        ipaddress.ip_address(args.ip)  # valide l'IP
        return [args.ip], f"IP {args.ip}"

    cidrs = args.subnet or getattr(args, "global_scan") or []
    ips, desc = [], []
    for cidr in cidrs:
        reseau = ipaddress.ip_network(cidr, strict=False)
        hotes = [str(h) for h in reseau.hosts()]
        if not hotes:  # /31 ou /32 : on scanne le réseau lui-même
            hotes = [str(h) for h in reseau]
        ips.extend(hotes)
        desc.append(str(reseau))
    return ips, ", ".join(desc)


# ---------------------------------------------------------------------------
# Boucle principale du scan
# ---------------------------------------------------------------------------
def lancer_scan(cibles, resultats_init, deja_scannes, cfg, vitesse,
                fichier_sortie, cibles_desc, fichier_etat, dns):
    file_attente = queue.Queue()
    for ip in cibles:
        file_attente.put(ip)

    resultats = list(resultats_init)
    compteur = [deja_scannes]
    total = deja_scannes + len(cibles)
    nb_threads = min(cfg["threads"], max(1, len(cibles)))

    print(f"[*] Cibles      : {cibles_desc}")
    print(f"[*] Total       : {total} hôte(s) à scanner "
          f"({deja_scannes} déjà traités)")
    print(f"[*] Vitesse     : {nb_threads} threads "
          f"(timeout {cfg['timeout']}s)")
    print(f"[*] Sortie      : {fichier_sortie}")
    print("[*] Entrée = pause/reprise | Ctrl+C = sauvegarder et quitter\n")

    threads = []
    for _ in range(nb_threads):
        t = threading.Thread(
            target=worker,
            args=(file_attente, resultats, compteur, cfg),
            daemon=True,
        )
        t.start()
        threads.append(t)

    threading.Thread(target=ecoute_clavier, daemon=True).start()

    # Boucle de progression (rafraîchie ~10 fois/s)
    debut = time.monotonic()
    try:
        while True:
            with lock:
                fait, trouves = compteur[0], len(resultats)
            pct = fait / total * 100 if total else 100
            ecoule = time.monotonic() - debut
            debit = (fait - deja_scannes) / ecoule if ecoule > 0 else 0
            restant = int((total - fait) / debit) if debit > 0 else 0
            rempli = int(pct / 100 * 25)
            barre = "#" * rempli + "-" * (25 - rempli)
            print(f"\r[>] [{barre}] {pct:5.1f}% | {fait}/{total} | "
                  f"actifs: {trouves} | {debit:6.0f} h/s | "
                  f"reste ~{restant // 60:02d}:{restant % 60:02d} | "
                  f"{'PAUSE' if pause_evt.is_set() else 'en cours'}   ",
                  end="", flush=True)
            if not any(t.is_alive() for t in threads):
                break
            time.sleep(0.1)
    except KeyboardInterrupt:
        pass
    finally:
        stop_evt.set()
        pause_evt.clear()

    # Récupération des IP non traitées (en cas d'arrêt)
    restantes = []
    while True:
        try:
            restantes.append(file_attente.get_nowait())
        except queue.Empty:
            break

    print()
    interrompu = bool(restantes)
    if interrompu:
        sauvegarder_etat(fichier_etat, restantes, resultats, compteur,
                         total, fichier_sortie, vitesse)
    else:
        print("[*] Scan terminé.")
        if os.path.exists(fichier_etat):
            os.remove(fichier_etat)

    if resultats and dns:
        print(f"[*] Résolution DNS inverse de {len(resultats)} hôte(s)...")
        resoudre_noms(resultats)

    ecrire_sortie(fichier_sortie, cibles_desc, resultats,
                  mode_append=interrompu or deja_scannes > 0)

    latences = [h["latence_ms"] for h in resultats
                if h["latence_ms"] is not None]
    moy = f" | latence moy. : {sum(latences) / len(latences):.1f} ms" \
        if latences else ""
    print(f"[*] Bilan : {len(resultats)} hôte(s) actif(s) "
          f"sur {compteur[0]} scannés.{moy}")


# ---------------------------------------------------------------------------
# Entrée du programme
# ---------------------------------------------------------------------------
def main():
    parser = argparse.ArgumentParser(
        description="Ping sweep multithreadé - TP01 Hacking éthique",
        formatter_class=argparse.RawDescriptionHelpFormatter,
        epilog=__doc__,
    )
    cibles = parser.add_mutually_exclusive_group()
    cibles.add_argument("--ip", metavar="IP",
                        help="Scanner une IP précise")
    cibles.add_argument("--subnet", metavar="CIDR", nargs="+",
                        help="Scanner un sous-réseau (ex: 192.168.1.0/24)")
    cibles.add_argument("--global", dest="global_scan", metavar="CIDR",
                        nargs="+",
                        help="Mode global : plusieurs sous-réseaux")

    parser.add_argument("--vitesse", choices=VITESSES.keys(),
                        help="Vitesse du scan : lent, moyen ou rapide "
                             "(défaut: moyen)")
    parser.add_argument("--threads", type=int, metavar="N",
                        help="Nombre de threads personnalisé "
                             "(surcharge --vitesse)")
    parser.add_argument("-o", "--output", metavar="FICHIER",
                        default="resultats_ping.txt",
                        help="Fichier de sortie "
                             "(défaut: resultats_ping.txt)")
    parser.add_argument("--no-dns", action="store_true",
                        help="Ne pas résoudre les noms d'hôtes "
                             "(DNS inverse)")
    parser.add_argument("--resume", nargs="?", const=FICHIER_ETAT_DEFAUT,
                        metavar="ETAT",
                        help="Reprendre un scan interrompu "
                             f"(fichier d'état, défaut: {FICHIER_ETAT_DEFAUT})")
    args = parser.parse_args()

    # --- Reprise d'un scan précédent ---
    if args.resume:
        if not os.path.exists(args.resume):
            parser.error(f"fichier d'état introuvable : {args.resume}")
        etat = charger_etat(args.resume)
        print(f"[*] Reprise du scan du {etat['date']} "
              f"({etat['scannes']}/{etat['total']} déjà scannés)")
        cibles = etat["cibles_restantes"]
        # Compatibilité avec les anciens fichiers d'état (IP en clair)
        resultats_init = [
            h if isinstance(h, dict) else
            {"ip": h, "latence_ms": None, "ttl": None,
             "os": "inconnu", "nom": ""}
            for h in etat["hotes_actifs"]
        ]
        deja_scannes = etat["scannes"]
        fichier_sortie = args.output if args.output != "resultats_ping.txt" \
            else etat["sortie"]
        cibles_desc = "reprise de scan"
        vitesse = args.vitesse or etat["vitesse"]
    else:
        if not (args.ip or args.subnet or args.global_scan):
            parser.error("précisez une cible : --ip, --subnet ou --global "
                         "(ou --resume)")
        try:
            cibles, cibles_desc = construire_cibles(args)
        except ValueError as e:
            parser.error(f"cible invalide : {e}")
        resultats_init, deja_scannes = [], 0
        fichier_sortie = args.output
        vitesse = args.vitesse or "moyen"

    cfg = dict(VITESSES[vitesse])
    if args.threads:
        cfg["threads"] = max(1, args.threads)

    fichier_etat = args.resume or FICHIER_ETAT_DEFAUT

    # --- Gestion de Ctrl+C ---
    def handler_ctrl_c(sig, frame):
        stop_evt.set()
        pause_evt.clear()
    signal.signal(signal.SIGINT, handler_ctrl_c)

    lancer_scan(cibles, resultats_init, deja_scannes, cfg, vitesse,
                fichier_sortie, cibles_desc, fichier_etat,
                dns=not args.no_dns)


if __name__ == "__main__":
    main()
