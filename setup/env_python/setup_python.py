#!/usr/bin/env python3
"""setup_python.py

Crée ou met à jour l'environnement virtuel `.venv` à la racine du dépôt
(parent de setup/), puis installe/maj les paquets listés dans
`setup/env_python/requirements.txt`.

Gère la contrainte Python de TensorFlow/Keras :
- Si Python >= 3.14, cherche un interpréteur 3.13/3.12/3.11/3.10.
- S'il n'en trouve pas, les paquets TensorFlow/Keras sont ignorés
  grâce aux conditions dans requirements.txt.

Usage :
    python3 setup_python.py              (Linux / macOS)
    python3 setup_python.py --python /usr/bin/python3.12
    python setup_python.py               (Windows)
"""

import argparse
import os
import platform
import re
import shutil
import subprocess
import sys
import venv

SCRIPT_DIR = os.path.dirname(os.path.abspath(__file__))
# Remonte de setup/env_python → setup → racine du dépôt
REPO_ROOT = os.path.dirname(os.path.dirname(SCRIPT_DIR))
VENV_DIR = os.path.join(REPO_ROOT, ".venv")
REQUIREMENTS = os.path.join(SCRIPT_DIR, "requirements.txt")
ML_PACKAGES = {"tensorflow", "keras"}
TF_MAX_PY = (3, 13)


def run(command, check=True):
    """Exécute une commande et affiche la ligne lancée."""
    print(f"$ {' '.join(command)}")
    return subprocess.run(command, check=check)


def get_python_version(python):
    """Retourne le tuple (major, minor, micro) de l'interpréteur, ou None."""
    try:
        result = subprocess.run(
            [python, "--version"],
            capture_output=True,
            text=True,
            check=True,
        )
        # python --version écrit parfois sur stderr
        text = (result.stdout or "") + (result.stderr or "")
        match = re.search(r"(\d+)\.(\d+)\.(\d+)", text)
        if match:
            return tuple(int(x) for x in match.groups())
    except (subprocess.CalledProcessError, FileNotFoundError, OSError):
        pass
    return None


def find_compatible_python():
    """Cherche un interpréteur Python compatible avec TensorFlow/Keras."""
    # Du plus récent au plus ancien supporté par TF
    candidates = ["python3.13", "python3.12", "python3.11", "python3.10"]
    for candidate in candidates:
        path = shutil.which(candidate)
        if not path:
            continue
        version = get_python_version(path)
        if version and (3, 10) <= version <= TF_MAX_PY:
            print(
                f"Interpréteur compatible trouvé : {path} ({'.'.join(map(str, version[:3]))})"
            )
            return path
    return None


def choose_python():
    """Choisit l'interpréteur à utiliser pour créer le venv."""
    parser = argparse.ArgumentParser(
        description="Installe ou met à jour l'environnement Python de Cours-3IL."
    )
    parser.add_argument(
        "--python",
        help="Chemin de l'interpréteur Python à utiliser (par défaut : python3 courant)",
    )
    parser.add_argument(
        "--force-ml",
        action="store_true",
        help="Force l'installation de TensorFlow/Keras même sur un venv 3.14+",
    )
    args = parser.parse_args()

    if args.python:
        python = args.python
    else:
        python = sys.executable

    version = get_python_version(python)
    if version is None:
        print(f"Impossible de déterminer la version de {python}")
        sys.exit(1)

    print(f"Interpréteur courant : {python} ({'.'.join(map(str, version[:3]))})")

    if version > TF_MAX_PY and not args.force_ml:
        compatible = find_compatible_python()
        if compatible:
            print(
                f"TensorFlow/Keras ne supportent pas Python {'.'.join(map(str, version[:3]))}."
            )
            print(f"Bascule vers {compatible} pour avoir TensorFlow/Keras.")
            python = compatible
            version = get_python_version(python)

    return python, version, args.force_ml


def get_venv_python():
    """Retourne le chemin de l'interpréteur Python du venv selon l'OS."""
    if platform.system() == "Windows":
        return os.path.join(VENV_DIR, "Scripts", "python.exe")
    return os.path.join(VENV_DIR, "bin", "python")


def get_existing_venv_version():
    """Renvoie la version de Python du venv existant, ou None."""
    venv_python = get_venv_python()
    if os.path.exists(venv_python):
        return get_python_version(venv_python)
    return None


def create_venv(python):
    """Crée le venv avec l'interpréteur choisi, supprime/recrée si version différente."""
    existing_version = get_existing_venv_version()
    target_version = get_python_version(python)

    if existing_version and existing_version != target_version:
        print(
            f"Le venv existe en Python {'.'.join(map(str, existing_version[:3]))}, "
            f"recréation avec Python {'.'.join(map(str, target_version[:3]))}..."
        )
        shutil.rmtree(VENV_DIR)

    if os.path.exists(VENV_DIR):
        print(f"Le venv existe déjà : {VENV_DIR}")
        return

    print(f"Création du venv avec {python}...")
    run([python, "-m", "venv", VENV_DIR])
    print("Venv créé.")


def upgrade_pip(venv_python):
    """Met à jour pip dans le venv."""
    run([venv_python, "-m", "pip", "install", "--upgrade", "pip"])


def install_requirements(venv_python, force_ml):
    """Installe ou met à jour les paquets depuis requirements.txt."""
    if not os.path.exists(REQUIREMENTS):
        print(f"Erreur : fichier {REQUIREMENTS} introuvable.")
        sys.exit(1)

    py_version = get_python_version(venv_python)

    if (py_version and py_version <= TF_MAX_PY) or force_ml:
        print("\nInstallation / mise à jour de toutes les dépendances...")
        run([venv_python, "-m", "pip", "install", "--upgrade", "-r", REQUIREMENTS])
    else:
        print(
            f"\nTensorFlow/Keras ne sont pas disponibles pour Python "
            f"{'.'.join(map(str, py_version[:3]))}."
        )
        print("Installation des dépendances de base (TensorFlow/Keras seront ignorés).")
        print(
            "Pour forcer leur installation (non recommandé), relance avec --force-ml.\n"
        )
        run([venv_python, "-m", "pip", "install", "--upgrade", "-r", REQUIREMENTS])


def register_jupyter_kernel(venv_python):
    """Enregistre le venv comme noyau Jupyter pour VS Code."""
    print("\nEnregistrement du noyau Jupyter (optionnel)...")
    try:
        run(
            [
                venv_python,
                "-m",
                "ipykernel",
                "install",
                "--user",
                "--name",
                "cours-3il",
                "--display-name",
                "Python (Cours-3IL)",
            ],
            check=False,
        )
    except Exception as e:
        print(f"Impossible d'enregistrer le noyau Jupyter : {e}")


def main():
    # Empêche de lancer depuis un venv existant
    if hasattr(sys, "real_prefix") or (
        hasattr(sys, "base_prefix") and sys.base_prefix != sys.prefix
    ):
        print("Le script est déjà lancé depuis un venv. Utilise ton interpréteur système.")
        sys.exit(1)

    python, version, force_ml = choose_python()
    create_venv(python)
    venv_python = get_venv_python()
    upgrade_pip(venv_python)
    install_requirements(venv_python, force_ml)
    register_jupyter_kernel(venv_python)

    print("\nEnvironnement prêt.")
    print(f"Interpréteur : {venv_python}")
    print("Dans VS Code : Ctrl+Shift+P → Python: Select Interpreter → .venv")


if __name__ == "__main__":
    main()
