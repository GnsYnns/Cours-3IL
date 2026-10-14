#!/usr/bin/env python3
"""
scan_global.py - Scan web complet d'un sous-réseau (TP01 + TP02 + TP03)
=======================================================================

Pipeline en vitesse "rapide" :
  1. ping_sweep.py   -> hôtes actifs du sous-réseau
  2. port_scan.py    -> ports web ouverts sur ces hôtes
  3. fuzzing_http.py -> fuzzing de chaque URL http(s)://hôte:port/

Usage :
  python3 scan_global.py <sous-réseau CIDR> [options]
  python3 scan_global.py --fichier resultats_ports.txt [options]

Options :
  --fichier F    lit les cibles web depuis un fichier (sortie de
                port_scan.py, liste 'IP:port' ou URLs) et passe
                directement à l'étape fuzzing
  -x EXTS        extensions pour le fuzzing (ex: 'php,txt')
  -c CODES       codes HTTP gardés par le fuzzer (ex: '200,301-399')
  -w FICHIER     wordlist pour le fuzzing (défaut: fuzz-Bo0oM.txt)

Exemples :
  python3 scan_global.py 10.72.200.0/24
  python3 scan_global.py 10.72.200.0/24 -x php,txt -c 200,301,302,403
  python3 scan_global.py --fichier resultats_ports.txt

Pendant le scan : Entrée = pause/reprise, Ctrl+C = sauvegarde de
l'état + arrêt (reprise via --resume sur le script concerné).
"""

import argparse
import ipaddress
import subprocess
import sys
from pathlib import Path

DIR = Path(__file__).resolve().parent
PING_SWEEP = DIR / "TP01" / "ping_sweep.py"
PORT_SCAN = DIR / "TP02" / "port_scan.py"
FUZZING = DIR / "TP03" / "fuzzing_http.py"
PING_OUT = DIR / "resultats_sweep.txt"
PORTS_OUT = DIR / "resultats_ports.txt"
FUZZ_OUT = DIR / "resultats_fuzz.txt"

# Ports considérés HTTPS
PORTS_HTTPS = {"443", "8443"}


def lancer(cmd, resume_cmd):
    """Lance une étape ; Ctrl+C arrête tout avec indication de reprise."""
    try:
        ret = subprocess.run(cmd).returncode
    except KeyboardInterrupt:
        print(f"\n[!] Interrompu. Reprendre avec : {resume_cmd}")
        sys.exit(130)
    if ret != 0:
        sys.exit(ret)


def nb_resultats(fichier):
    """Compte les lignes de résultats (non commentées) d'un fichier."""
    nb = 0
    with open(fichier) as f:
        for ligne in f:
            if ligne.strip() and not ligne.lstrip().startswith("#"):
                nb += 1
    return nb


def lire_cibles_web(fichier):
    """Extrait les URLs web d'un fichier : sortie port_scan (IP | port),
    lignes 'IP:port', IP seule (port 80) ou URLs http(s) directes."""
    urls, vus = [], set()
    with open(fichier) as f:
        for ligne in f:
            l = ligne.strip()
            if not l or l.startswith("#"):
                continue
            if l.startswith(("http://", "https://")):
                url = l
            else:
                champs = [c.strip() for c in l.split("|")]
                ip, port = champs[0], "80"
                if ":" in ip:  # format 'IP:port'
                    ip, _, port = ip.rpartition(":")
                if len(champs) > 1 and champs[1].split()[0].isdigit():
                    port = champs[1].split()[0]
                try:
                    ipaddress.ip_address(ip)
                except ValueError:
                    continue
                scheme = "https" if port in PORTS_HTTPS else "http"
                url = f"{scheme}://{ip}:{port}/"
            if url not in vus:
                vus.add(url)
                urls.append(url)
    return urls


def main():
    parser = argparse.ArgumentParser(
        description="Scan web complet d'un sous-réseau - TP Hacking éthique",
        formatter_class=argparse.RawDescriptionHelpFormatter,
        epilog=__doc__,
    )
    parser.add_argument("cidr", nargs="?", metavar="CIDR",
                        help="Sous-réseau à scanner (ex: 10.72.200.0/24)")
    parser.add_argument("--fichier", metavar="FICHIER",
                        help="Fichier de cibles web (sortie port_scan, "
                             "IP:port ou URLs) -> fuzzing direct")
    parser.add_argument("-x", "--extensions", metavar="EXTS", default="",
                        help="Extensions pour le fuzzing (ex: 'php,txt')")
    parser.add_argument("-c", "--codes", metavar="SPEC", default=None,
                        help="Codes HTTP gardés par le fuzzer "
                             "(ex: '200,301-399')")
    parser.add_argument("-w", "--wordlist", metavar="FICHIER",
                        default=None,
                        help="Wordlist pour le fuzzing "
                             "(défaut: fuzz-Bo0oM.txt)")
    args = parser.parse_args()

    opts_fuzz = []
    if args.extensions:
        opts_fuzz += ["--extensions", args.extensions]
    if args.codes:
        opts_fuzz += ["--codes", args.codes]
    if args.wordlist:
        opts_fuzz += ["-w", args.wordlist]

    # --- Mode fichier : fuzzing direct sur les cibles web ---
    if args.fichier:
        urls = lire_cibles_web(args.fichier)
    else:
        if not args.cidr:
            parser.error("précisez un sous-réseau CIDR (ou --fichier)")

        # --- Étape 1 : ping sweep ---
        print("=" * 60)
        print(f" Étape 1/3 : ping sweep sur {args.cidr} (rapide)")
        print("=" * 60, flush=True)
        lancer([sys.executable, str(PING_SWEEP), "--subnet", args.cidr,
                "--vitesse", "rapide", "-o", str(PING_OUT)],
               f"{PING_SWEEP} --resume")

        nb = nb_resultats(PING_OUT)
        if nb == 0:
            print(f"\n[!] Aucun hôte actif sur {args.cidr} : arrêt.")
            sys.exit(0)

        # --- Étape 2 : scan des ports web ---
        print(flush=True)
        print("=" * 60)
        print(f" Étape 2/3 : scan des ports web sur {nb} hôte(s) (rapide)")
        print("=" * 60, flush=True)
        lancer([sys.executable, str(PORT_SCAN), "--hotes", str(PING_OUT),
                "--ports", "web", "--vitesse", "rapide", "-o",
                str(PORTS_OUT)],
               f"{PORT_SCAN} --resume")

        urls = lire_cibles_web(PORTS_OUT)
        if not urls:
            print("\n[!] Aucun port web ouvert : fuzzing annulé.")
            sys.exit(0)

    # --- Étape 3 : fuzzing HTTP sur chaque URL ---
    print(flush=True)
    print("=" * 60)
    print(f" Étape 3/3 : fuzzing HTTP sur {len(urls)} cible(s) (rapide)")
    print("=" * 60, flush=True)
    FUZZ_OUT.unlink(missing_ok=True)  # repart d'un fichier propre
    for i, url in enumerate(urls, 1):
        print(f"\n--- Cible {i}/{len(urls)} : {url} "
              f"{'-' * max(0, 40 - len(url))}", flush=True)
        lancer([sys.executable, str(FUZZING), "--url", url,
                "--vitesse", "rapide", "-o", str(FUZZ_OUT), "--append"]
               + opts_fuzz,
               f"{FUZZING} --resume")

    print()
    print("[*] Terminé. Résultats :")
    print(f"    - hôtes actifs  : {PING_OUT}")
    print(f"    - ports web     : {PORTS_OUT}")
    print(f"    - fuzzing HTTP  : {FUZZ_OUT}")


if __name__ == "__main__":
    main()
