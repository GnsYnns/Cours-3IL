# 🚀 Installation de Devin (IDE) sur Fedora KDE

Ce guide explique comment installer manuellement l'IDE Devin (ou Windsurf) à partir de son archive `.tar.gz` pour l'intégrer parfaitement à l'environnement KDE.

## 1. Extraction de l'archive dans `/opt`
Le dossier `/opt` est l'emplacement standard sous Linux pour les logiciels tiers installés manuellement.

Dans le terminal, place-toi dans le dossier où se trouve l'archive téléchargée, puis lance l'extraction :

```bash
# Remplacer le nom du fichier par la version exacte téléchargée
sudo tar -xzf Devin-linux-x64-3.5.17.tar.gz -C /opt/

```

## 2. Création du lien symbolique

Pour pouvoir lancer l'IDE depuis n'importe quel terminal en tapant simplement `devin`, il faut créer un lien dans `/usr/local/bin` :

```bash
# Remplace "Devin-linux-x64" par le nom exact du dossier extrait si besoin
sudo ln -s /opt/Devin-linux-x64/devin /usr/local/bin/devin

```

## 3. Création du raccourci (Fichier `.desktop`)

Pour que Devin apparaisse dans le menu des applications KDE (le lanceur en bas à gauche), il faut créer un fichier Desktop.

Ouvre (ou crée) le fichier de raccourci :

```bash
nano ~/.local/share/applications/devin.desktop

```

Colle ce contenu à l'intérieur (vérifie bien que les chemins correspondent au dossier dans `/opt`) :

```ini
[Desktop Entry]
Name=Devin
Comment=AI Software Engineer IDE
Exec=/opt/Devin-linux-x64/devin %F
Icon=/opt/Devin-linux-x64/resources/app/resources/linux/code.png
Terminal=false
Type=Application
Categories=Development;IDE;

```

Sauvegarde (`Ctrl+O`, Entrée) puis quitte (`Ctrl+X`).
L'IDE est maintenant installé et apparaîtra dans tes applications KDE !