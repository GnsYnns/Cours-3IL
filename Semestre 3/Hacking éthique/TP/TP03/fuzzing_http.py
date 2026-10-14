#!/usr/bin/env python3
"""
TP03 - Fuzzing HTTP multithreadé
================================

Découverte de chemins (dossiers, fichiers) sur un serveur HTTP par
force brute avec une wordlist, multithreading paramétrable, fichier
de sortie, et possibilité de pause / reprise.

Filtres possibles :
  - extensions  : --extensions php,aspx,txt  (teste mot + mot.ext)
  - codes HTTP  : --codes 200,301,500  ou  --codes 200-399
                  (par défaut : tout sauf les codes "inintéressants"
                   comme 404)

Exemples
--------
  # Fuzzing simple avec la wordlist par défaut
  python3 fuzzing_http.py --url http://10.72.200.75/

  # Avec extensions PHP + filtrage de codes
  python3 fuzzing_http.py --url http://10.72.200.75/dvwa/ \\
      --extensions php,txt --codes 200,301,302,403

  # Wordlist personnalisée en mode rapide
  python3 fuzzing_http.py --url http://10.72.200.75/ -w grosse_liste.txt \\
      --vitesse rapide -o resultats_fuzz.txt

  # Reprendre un scan interrompu (Ctrl+C pendant le scan)
  python3 fuzzing_http.py --resume

Pendant le scan
---------------
  Entrée  : pause / reprendre
  Ctrl+C  : sauvegarder l'état et quitter (reprise avec --resume)
"""

import argparse
import http.client
import json
import os
import queue
import signal
import ssl
import sys
import threading
import time
from datetime import datetime
from urllib.parse import urlsplit

# ---------------------------------------------------------------------------
# Configuration des 3 vitesses (multithreading paramétrable)
# ---------------------------------------------------------------------------
VITESSES = {
    "lent":   {"threads": 5,  "timeout": 5, "delai": 0.2},
    "moyen":  {"threads": 20, "timeout": 3, "delai": 0.0},
    "rapide": {"threads": 60, "timeout": 2, "delai": 0.0},
}

FICHIER_ETAT_DEFAUT = "fuzzing_etat.json"
WORDLIST_DEFAUT = os.path.join(os.path.dirname(os.path.abspath(__file__)),
                               "fuzz-Bo0oM.txt")
USER_AGENT = "TP03-fuzzer/1.0"

# Événements de contrôle partagés entre les threads
pause_evt = threading.Event()   # positionné = scan en pause
stop_evt = threading.Event()    # positionné = arrêt + sauvegarde
lock = threading.Lock()

# Contexte TLS permissif (auto-signés fréquents en labo)
CTX_SSL = ssl.create_default_context()
CTX_SSL.check_hostname = False
CTX_SSL.verify_mode = ssl.CERT_NONE


# ---------------------------------------------------------------------------
# Requête HTTP d'un chemin
# Retourne un dict d'infos si la requête aboutit, None en cas d'erreur
# réseau. Seuls les codes filtrés sont conservés par le worker.
# ---------------------------------------------------------------------------
def requete(cible, chemin, timeout):
    scheme, host, port, base = cible
    if scheme == "https":
        conn = http.client.HTTPSConnection(host, port, timeout=timeout,
                                         context=CTX_SSL)
    else:
        conn = http.client.HTTPConnection(host, port, timeout=timeout)
    try:
        conn.request("GET", base + chemin,
                     headers={"User-Agent": USER_AGENT,
                              "Connection": "close"})
        rep = conn.getresponse()
        corps = rep.read()
        return {"chemin": chemin, "code": rep.status,
                "taille": len(corps),
                "redirection": rep.getheader("Location") or ""}
    except (OSError, http.client.HTTPException):
        return None
    finally:
        conn.close()


# ---------------------------------------------------------------------------
# Thread de travail : dépile les chemins, requête, enregistre les résultats
# ---------------------------------------------------------------------------
def worker(file_attente, resultats, compteur, cfg, cible, codes_ok):
    while not stop_evt.is_set():
        # Attente tant que le scan est en pause
        while pause_evt.is_set() and not stop_evt.is_set():
            time.sleep(0.1)
        if stop_evt.is_set():
            return
        try:
            chemin = file_attente.get(timeout=0.3)
        except queue.Empty:
            return
        info = requete(cible, chemin, cfg["timeout"])
        if cfg["delai"]:
            time.sleep(cfg["delai"])
        if info is not None and info["code"] in codes_ok:
            with lock:
                resultats.append(info)
                redir = f" | -> {info['redirection'][:50]}" \
                    if info["redirection"] else ""
                print(f"\r{' ' * 120}\r[+] /{info['chemin']:<35} | "
                      f"{info['code']} | {info['taille']:>7} o{redir}")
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
                     sortie, vitesse, url, codes_spec):
    etat = {
        "taches_restantes": restantes,
        "resultats": sorted(resultats, key=lambda h: (h["code"],
                                                      h["chemin"])),
        "scannes": compteur[0],
        "total": total,
        "sortie": sortie,
        "vitesse": vitesse,
        "url": url,
        "codes": codes_spec,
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
    tri = sorted(resultats, key=lambda h: (h["code"], h["chemin"]))
    with open(fichier_sortie, mode) as f:
        f.write(f"# Fuzzing HTTP - {datetime.now():%d/%m/%Y %H:%M:%S}\n")
        f.write(f"# Cibles : {cibles_desc}\n")
        f.write(f"# Chemins trouvés ({len(tri)}) :\n")
        f.write(f"# {'Chemin':<40} | {'Code':>4} | {'Taille':>9} | "
                f"Redirection\n")
        for h in tri:
            f.write(f"/{h['chemin']:<40} | {h['code']:>4} | "
                    f"{h['taille']:>7} o | {h['redirection']}\n")
        f.write("\n")
    print(f"[*] Résultats écrits dans '{fichier_sortie}'")


# ---------------------------------------------------------------------------
# Construction de la liste des chemins à tester
# ---------------------------------------------------------------------------
def parser_cible(url):
    """Découpe l'URL en (scheme, host, port, chemin_base)."""
    if "://" not in url:
        url = "http://" + url
    parties = urlsplit(url)
    if parties.scheme not in ("http", "https") or not parties.hostname:
        raise ValueError(f"URL invalide : {url}")
    port = parties.port or (443 if parties.scheme == "https" else 80)
    base = parties.path or "/"
    if not base.endswith("/"):
        base += "/"
    return parties.scheme, parties.hostname, port, base


def construire_chemins(wordlist, extensions):
    """Génère les chemins : chaque mot + mot.ext pour chaque extension."""
    chemins = []
    with open(wordlist) as f:
        for ligne in f:
            mot = ligne.strip().lstrip("/")
            if not mot or mot.startswith("#"):
                continue
            chemins.append(mot)
            # On n'étend pas les mots contenant déjà une extension/point
            if "." not in mot:
                for ext in extensions:
                    chemins.append(f"{mot}.{ext.lstrip('.')}")
    return chemins


def parser_codes(spec):
    """Parse une spec de codes : '200,301,500' ou plages '200-399'."""
    codes = set()
    for morceau in spec.split(","):
        morceau = morceau.strip()
        if "-" in morceau:
            debut, fin = morceau.split("-", 1)
            codes.update(range(int(debut), int(fin) + 1))
        else:
            codes.add(int(morceau))
    if not all(100 <= c <= 599 for c in codes):
        raise ValueError("codes HTTP hors plage 100-599")
    return codes


# ---------------------------------------------------------------------------
# Boucle principale du scan
# ---------------------------------------------------------------------------
def lancer_scan(taches, resultats_init, deja_scannes, cfg, vitesse,
                fichier_sortie, cibles_desc, fichier_etat, cible, codes_ok,
                url, codes_spec, append):
    file_attente = queue.Queue()
    for tache in taches:
        file_attente.put(tache)

    resultats = list(resultats_init)
    compteur = [deja_scannes]
    total = deja_scannes + len(taches)
    nb_threads = min(cfg["threads"], max(1, len(taches)))

    print(f"[*] Cibles      : {cibles_desc}")
    print(f"[*] Total       : {total} requête(s) "
          f"({deja_scannes} déjà traitées)")
    print(f"[*] Vitesse     : {nb_threads} threads "
          f"(timeout {cfg['timeout']}s)")
    print(f"[*] Codes       : {sorted(codes_ok)}")
    print(f"[*] Sortie      : {fichier_sortie}")
    print("[*] Entrée = pause/reprise | Ctrl+C = sauvegarder et quitter\n")

    threads = []
    for _ in range(nb_threads):
        t = threading.Thread(
            target=worker,
            args=(file_attente, resultats, compteur, cfg, cible, codes_ok),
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
                  f"trouvés: {trouves} | {debit:6.0f} r/s | "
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
            restantes.append(file_attente.get_nowait())
        except queue.Empty:
            break

    print()
    interrompu = bool(restantes)
    if interrompu:
        sauvegarder_etat(fichier_etat, restantes, resultats, compteur,
                         total, fichier_sortie, vitesse, url, codes_spec)
    else:
        print("[*] Scan terminé.")
        if os.path.exists(fichier_etat):
            os.remove(fichier_etat)

    ecrire_sortie(fichier_sortie, cibles_desc, resultats,
                  mode_append=append or interrompu or deja_scannes > 0)

    # Bilan : répartition par code HTTP
    par_code = {}
    for h in resultats:
        par_code[h["code"]] = par_code.get(h["code"], 0) + 1
    detail = " | ".join(f"{code}: {n}" for code, n in sorted(par_code.items()))
    print(f"[*] Bilan : {len(resultats)} chemin(s) trouvé(s) "
          f"sur {compteur[0]} testés.{(' | ' + detail) if detail else ''}")


# ---------------------------------------------------------------------------
# Entrée du programme
# ---------------------------------------------------------------------------
def main():
    parser = argparse.ArgumentParser(
        description="Fuzzing HTTP multithreadé - TP03 Hacking éthique",
        formatter_class=argparse.RawDescriptionHelpFormatter,
        epilog=__doc__,
    )
    parser.add_argument("--url", metavar="URL",
                        help="URL de base à fuzzer (ex: http://10.0.0.1/dvwa/)")
    parser.add_argument("-w", "--wordlist", metavar="FICHIER",
                        default=WORDLIST_DEFAUT,
                        help="Wordlist de chemins "
                             "(défaut: fuzz-Bo0oM.txt à côté du script)")
    parser.add_argument("-x", "--extensions", metavar="EXTS",
                        default="",
                        help="Extensions à tester : 'php,aspx,txt' "
                             "(teste mot + mot.ext)")
    parser.add_argument("-c", "--codes", metavar="SPEC",
                        default="200-399,401,403,405,500",
                        help="Codes HTTP à garder : '200,301' ou plages "
                             "'200-399' (défaut: 200-399,401,403,405,500)")
    parser.add_argument("--vitesse", choices=VITESSES.keys(),
                        help="Vitesse du scan : lent, moyen ou rapide "
                             "(défaut: moyen)")
    parser.add_argument("--threads", type=int, metavar="N",
                        help="Nombre de threads personnalisé "
                             "(surcharge --vitesse)")
    parser.add_argument("-o", "--output", metavar="FICHIER",
                        default="resultats_fuzz.txt",
                        help="Fichier de sortie "
                             "(défaut: resultats_fuzz.txt)")
    parser.add_argument("--append", action="store_true",
                        help="Ajoute les résultats au fichier de sortie "
                             "au lieu de l'écraser")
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
        taches = etat["taches_restantes"]
        resultats_init = etat["resultats"]
        deja_scannes = etat["scannes"]
        fichier_sortie = args.output if args.output != "resultats_fuzz.txt" \
            else etat["sortie"]
        try:
            cible = parser_cible(etat["url"])
            codes_ok = parser_codes(etat["codes"])
        except ValueError as e:
            parser.error(f"état invalide : {e}")
        cibles_desc = f"reprise de scan sur {etat['url']}"
        vitesse = args.vitesse or etat["vitesse"]
        url, codes_spec = etat["url"], etat["codes"]
    else:
        if not args.url:
            parser.error("précisez une cible : --url (ou --resume)")
        if not os.path.exists(args.wordlist):
            parser.error(f"wordlist introuvable : {args.wordlist}")
        try:
            cible = parser_cible(args.url)
            codes_ok = parser_codes(args.codes)
            extensions = [e.strip() for e in args.extensions.split(",")
                          if e.strip()]
            taches = construire_chemins(args.wordlist, extensions)
        except ValueError as e:
            parser.error(str(e))
        scheme, host, port, _ = cible
        cibles_desc = (f"{scheme}://{host}:{port} | "
                       f"wordlist {args.wordlist} ({len(taches)} chemins)")
        if extensions:
            cibles_desc += f" | extensions : {args.extensions}"
        resultats_init, deja_scannes = [], 0
        fichier_sortie = args.output
        vitesse = args.vitesse or "moyen"
        url, codes_spec = args.url, args.codes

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
                fichier_sortie, cibles_desc, fichier_etat, cible, codes_ok,
                url, codes_spec, args.append)


if __name__ == "__main__":
    main()
