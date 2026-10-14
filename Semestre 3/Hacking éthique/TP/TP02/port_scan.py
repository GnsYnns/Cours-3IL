#!/usr/bin/env python3
"""
TP02 - Scan de ports TCP multithreadé
=====================================

Scan de ports (TCP connect) d'une IP précise, d'un ou plusieurs
sous-réseaux, ou d'une liste d'hôtes issue du fichier de sortie de
ping_sweep.py (TP01). Multithreading paramétrable, fichier de
sortie, et possibilité de pause / reprise.

Pour chaque port ouvert, le script relève : l'IP, le port, le
service probable, la latence de connexion et la bannière éventuelle.

Exemples
--------
  # Scanner les ports courants d'une IP
  python3 port_scan.py --ip 10.72.200.1

  # Ports personnalisés (liste et/ou plages)
  python3 port_scan.py --ip 10.72.200.1 --ports 22,80,443,8000-8100

  # Que les ports web (catégories : web, acces, bdd, mail, fichiers, dns)
  python3 port_scan.py --hotes ../resultats.txt --ports web

  # Tous les ports, en mode rapide
  python3 port_scan.py --ip 10.72.200.1 --ports tous --vitesse rapide

  # Hôtes issus du fichier de sortie de ping_sweep.py (TP01)
  python3 port_scan.py --hotes ../resultats.txt --ports commun

  # Plusieurs sous-réseaux
  python3 port_scan.py --global 10.72.200.0/24 10.72.201.0/24

  # Reprendre un scan interrompu (Ctrl+C pendant le scan)
  python3 port_scan.py --resume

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
import signal
import socket
import sys
import threading
import time
from datetime import datetime

# ---------------------------------------------------------------------------
# Configuration des 3 vitesses (multithreading paramétrable)
# ---------------------------------------------------------------------------
VITESSES = {
    "lent":   {"threads": 10,  "timeout": 2.0, "delai": 0.05},
    "moyen":  {"threads": 50,  "timeout": 1.0, "delai": 0.0},
    "rapide": {"threads": 200, "timeout": 0.5, "delai": 0.0},
}

# Ports les plus couramment ouverts
PORTS_COMMUNS = [
    21, 22, 23, 25, 53, 80, 110, 111, 135, 139, 143, 443, 445, 465,
    587, 993, 995, 1723, 3306, 3389, 5432, 5900, 6379, 8080, 8443,
]

# Catégories de ports (utilisables dans --ports : 'web', 'web,bdd'...)
TYPES_PORTS = {
    "web":      [80, 443, 8000, 8008, 8080, 8081, 8443, 8888],
    "acces":    [22, 23, 3389, 5900, 5985, 5986],
    "bdd":      [1433, 1521, 3306, 5432, 6379, 9200, 27017],
    "mail":     [25, 110, 143, 465, 587, 993, 995],
    "fichiers": [21, 111, 139, 445, 2049],
    "dns":      [53],
}

FICHIER_ETAT_DEFAUT = "port_scan_etat.json"

# Événements de contrôle partagés entre les threads
pause_evt = threading.Event()   # positionné = scan en pause
stop_evt = threading.Event()    # positionné = arrêt + sauvegarde
lock = threading.Lock()


# ---------------------------------------------------------------------------
# Scan d'un port TCP (connexion complète + récupération de bannière)
# Retourne un dict d'infos si le port est ouvert, None sinon.
# ---------------------------------------------------------------------------
# Ports connus absents (ou peu fiables) dans /etc/services
PORTS_SUPPLEMENTAIRES = {
    902: "vmware-auth", 913: "vmware-auth",
    1801: "msmq", 2103: "zephyr", 2105: "eklogin", 2107: "msmq-mgmt",
    3260: "iscsi",
    5900: "vnc", 5985: "winrm", 5986: "winrm-https",
    7680: "wudo", 8009: "ajp13", 8180: "http-alt", 8787: "drb",
    47001: "winrm",
}


def service_probable(port, banniere=""):
    """Nom du service : la bannière d'abord (la plus fiable), puis
    /etc/services, puis la table interne, sinon 'inconnu'."""
    # Identification par la bannière reçue
    b = banniere.lower()
    if banniere.startswith("SSH-"):
        return "ssh"
    if "rfb" in b:
        return "vnc"
    if "vmware authentication" in b:
        return "vmware-auth"
    if "ftp" in b:
        return "ftp"
    if "smtp" in b or "esmtp" in b:
        return "smtp"
    if b.startswith("http/"):
        return "http"
    try:
        return socket.getservbyport(port, "tcp")
    except OSError:
        pass
    return PORTS_SUPPLEMENTAIRES.get(port, "inconnu")


def grab_banniere(sock):
    """Essaie de lire une bannière envoyée par le service (SSH, FTP...)."""
    try:
        sock.settimeout(0.6)
        data = sock.recv(256)
        return data.decode("utf-8", errors="replace").strip()[:60]
    except (socket.timeout, OSError):
        return ""


def scan_port(ip, port, timeout):
    t0 = time.perf_counter()
    try:
        sock = socket.create_connection((ip, port), timeout=timeout)
    except (socket.timeout, ConnectionRefusedError, OSError):
        return None
    latence_ms = (time.perf_counter() - t0) * 1000
    banniere = grab_banniere(sock)
    sock.close()
    return {"ip": ip, "port": port,
            "service": service_probable(port, banniere),
            "latence_ms": round(latence_ms, 2), "banniere": banniere}


# ---------------------------------------------------------------------------
# Thread de travail : dépile les (ip, port), scanne, enregistre les résultats
# ---------------------------------------------------------------------------
def worker(file_attente, resultats, compteur, cfg):
    while not stop_evt.is_set():
        # Attente tant que le scan est en pause
        while pause_evt.is_set() and not stop_evt.is_set():
            time.sleep(0.1)
        if stop_evt.is_set():
            return
        try:
            ip, nom, port = file_attente.get(timeout=0.3)
        except queue.Empty:
            return
        info = scan_port(ip, port, cfg["timeout"])
        if cfg["delai"]:
            time.sleep(cfg["delai"])
        if info is not None:
            info["nom"] = nom
            with lock:
                resultats.append(info)
                ban = f" | {info['banniere'][:40]}" if info["banniere"] else ""
                print(f"\r{' ' * 120}\r[+] {info['ip']:<15}:{info['port']:<5} | "
                      f"{info['service']:<12} | "
                      f"{info['latence_ms']:>7} ms{ban}")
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
def sauvegarder_etat(fichier_etat, restantes, resultats, compteur, total,
                     sortie, vitesse):
    etat = {
        "taches_restantes": restantes,  # liste de "ip|nom|port"
        "ports_ouverts": sorted(resultats,
                                key=lambda h: (ipaddress.ip_address(h["ip"]),
                                               h["port"])),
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
def ecrire_sortie(fichier_sortie, cibles_desc, resultats, mode_append=False):
    mode = "a" if mode_append else "w"
    tri = sorted(resultats, key=lambda h: (ipaddress.ip_address(h["ip"]),
                                           h["port"]))
    with open(fichier_sortie, mode) as f:
        f.write(f"# Scan de ports - {datetime.now():%d/%m/%Y %H:%M:%S}\n")
        f.write(f"# Cibles : {cibles_desc}\n")
        f.write(f"# Ports ouverts ({len(tri)}) :\n")
        f.write(f"# {'IP':<15} | {'Port':>5} | {'Service':<12} | "
                f"{'Latence':>9} | {'Nom d hote':<32} | Banniere\n")
        for h in tri:
            nom = (h.get("nom") or "-")[:32]
            f.write(f"{h['ip']:<16} | {h['port']:>5} | "
                    f"{h['service']:<12} | {h['latence_ms']:>7} ms | "
                    f"{nom:<32} | {h['banniere']}\n")
        f.write("\n")
    print(f"[*] Résultats écrits dans '{fichier_sortie}'")


# ---------------------------------------------------------------------------
# Construction de la liste des hôtes et des ports
# ---------------------------------------------------------------------------
def lire_hotes_fichier(fichier):
    """Lit les IP (et noms) depuis un fichier de sortie de ping_sweep.py."""
    hotes = []
    with open(fichier) as f:
        for ligne in f:
            ligne = ligne.strip()
            if not ligne or ligne.startswith("#"):
                continue
            champs = [c.strip() for c in ligne.split("|")]
            try:
                ipaddress.ip_address(champs[0])
            except ValueError:
                continue
            nom = champs[1] if len(champs) > 1 and champs[1] != "-" else ""
            hotes.append({"ip": champs[0], "nom": nom})
    return hotes


def construire_hotes(args):
    """Retourne (liste_de_{ip, nom}, description) selon le mode choisi."""
    if args.ip:
        ipaddress.ip_address(args.ip)  # valide l'IP
        return [{"ip": args.ip, "nom": ""}], f"IP {args.ip}"

    if args.hotes:
        hotes = lire_hotes_fichier(args.hotes)
        if not hotes:
            raise ValueError(f"aucune IP valide dans '{args.hotes}'")
        # Dédupliquer en conservant l'ordre
        vus = set()
        hotes = [h for h in hotes if not (h["ip"] in vus or vus.add(h["ip"]))]
        return hotes, f"fichier {args.hotes} ({len(hotes)} hôte(s))"

    cidrs = args.subnet or getattr(args, "global_scan") or []
    hotes, desc = [], []
    for cidr in cidrs:
        reseau = ipaddress.ip_network(cidr, strict=False)
        ips = [str(h) for h in reseau.hosts()] or [str(h) for h in reseau]
        hotes.extend({"ip": ip, "nom": ""} for ip in ips)
        desc.append(str(reseau))
    return hotes, ", ".join(desc)


def construire_ports(spec):
    """Parse une spec de ports : 'commun', 'tous', catégories ('web',
    'acces', 'bdd', 'mail', 'fichiers', 'dns'), listes '22,80' et
    plages '1-1024' (combinables : 'web,3306,9000-9100')."""
    if spec == "commun":
        return list(PORTS_COMMUNS)
    if spec == "tous":
        return list(range(1, 65536))
    ports = set()
    for morceau in spec.split(","):
        morceau = morceau.strip().lower()
        if morceau in TYPES_PORTS:
            ports.update(TYPES_PORTS[morceau])
        elif morceau == "commun":
            ports.update(PORTS_COMMUNS)
        elif morceau == "tous":
            ports.update(range(1, 65536))
        elif "-" in morceau:
            debut, fin = morceau.split("-", 1)
            ports.update(range(int(debut), int(fin) + 1))
        elif morceau.isdigit():
            ports.add(int(morceau))
        else:
            raise ValueError(
                f"'{morceau}' invalide (port, plage ou catégorie parmi : "
                f"{', '.join(TYPES_PORTS)})")
    if not all(1 <= p <= 65535 for p in ports):
        raise ValueError("ports hors plage 1-65535")
    return sorted(ports)


# ---------------------------------------------------------------------------
# Boucle principale du scan
# ---------------------------------------------------------------------------
def lancer_scan(taches, resultats_init, deja_scannes, cfg, vitesse,
                fichier_sortie, cibles_desc, fichier_etat):
    file_attente = queue.Queue()
    for tache in taches:
        file_attente.put(tache)

    resultats = list(resultats_init)
    compteur = [deja_scannes]
    total = deja_scannes + len(taches)
    nb_threads = min(cfg["threads"], max(1, len(taches)))

    print(f"[*] Cibles      : {cibles_desc}")
    print(f"[*] Total       : {total} test(s) port(s) "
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
                  f"ouverts: {trouves} | {debit:6.0f} t/s | "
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

    # Récupération des tâches non traitées (en cas d'arrêt)
    restantes = []
    while True:
        try:
            ip, nom, port = file_attente.get_nowait()
            restantes.append(f"{ip}|{nom}|{port}")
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

    ecrire_sortie(fichier_sortie, cibles_desc, resultats,
                  mode_append=interrompu or deja_scannes > 0)

    latences = [h["latence_ms"] for h in resultats
                if h["latence_ms"] is not None]
    moy = f" | latence moy. : {sum(latences) / len(latences):.1f} ms" \
        if latences else ""
    print(f"[*] Bilan : {len(resultats)} port(s) ouvert(s) "
          f"sur {compteur[0]} testés.{moy}")


# ---------------------------------------------------------------------------
# Entrée du programme
# ---------------------------------------------------------------------------
def main():
    parser = argparse.ArgumentParser(
        description="Scan de ports TCP multithreadé - TP02 Hacking éthique",
        formatter_class=argparse.RawDescriptionHelpFormatter,
        epilog=__doc__,
    )
    cibles = parser.add_mutually_exclusive_group()
    cibles.add_argument("--ip", metavar="IP",
                        help="Scanner une IP précise")
    cibles.add_argument("--subnet", metavar="CIDR", nargs="+",
                        help="Scanner un sous-réseau (ex: 10.72.200.0/24)")
    cibles.add_argument("--global", dest="global_scan", metavar="CIDR",
                        nargs="+",
                        help="Mode global : plusieurs sous-réseaux")
    cibles.add_argument("--hotes", metavar="FICHIER",
                        help="Fichier de sortie de ping_sweep.py "
                             "(hôtes actifs à scanner)")

    parser.add_argument("--ports", metavar="SPEC", default="commun",
                        help="Ports à scanner : 'commun' (défaut), 'tous', "
                             "catégories (web, acces, bdd, mail, fichiers, "
                             "dns), liste '22,80,443' ou plages '1-1024' "
                             "(combinables : 'web,3306')")
    parser.add_argument("--vitesse", choices=VITESSES.keys(),
                        help="Vitesse du scan : lent, moyen ou rapide "
                             "(défaut: moyen)")
    parser.add_argument("--threads", type=int, metavar="N",
                        help="Nombre de threads personnalisé "
                             "(surcharge --vitesse)")
    parser.add_argument("-o", "--output", metavar="FICHIER",
                        default="resultats_ports.txt",
                        help="Fichier de sortie "
                             "(défaut: resultats_ports.txt)")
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
        taches = []
        for t in etat["taches_restantes"]:
            ip, nom, port = t.split("|")
            taches.append((ip, nom, int(port)))
        resultats_init = etat["ports_ouverts"]
        deja_scannes = etat["scannes"]
        fichier_sortie = args.output if args.output != "resultats_ports.txt" \
            else etat["sortie"]
        cibles_desc = "reprise de scan"
        vitesse = args.vitesse or etat["vitesse"]
    else:
        if not (args.ip or args.subnet or args.global_scan or args.hotes):
            parser.error("précisez une cible : --ip, --subnet, --global "
                         "ou --hotes (ou --resume)")
        try:
            hotes, cibles_desc = construire_hotes(args)
            ports = construire_ports(args.ports)
        except (ValueError, FileNotFoundError) as e:
            parser.error(f"cible invalide : {e}")
        taches = [(h["ip"], h["nom"], p) for h in hotes for p in ports]
        cibles_desc += f" | ports : {args.ports} ({len(ports)})"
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

    lancer_scan(taches, resultats_init, deja_scannes, cfg, vitesse,
                fichier_sortie, cibles_desc, fichier_etat)


if __name__ == "__main__":
    main()
