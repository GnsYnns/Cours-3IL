#!/bin/bash

# Demander le mot de passe sudo dès le début pour ne pas être interrompu
sudo -v

echo "========================================================"
echo "🚀 Démarrage du script de post-installation Fedora KDE"
echo "========================================================"

echo -e "\n📦 1. Mise à jour complète du système (DNF5)..."
sudo dnf upgrade --refresh -y

echo -e "\n🖥️  2. Installation des pilotes VMware (Fluidité et presse-papier)..."
sudo dnf install open-vm-tools-desktop -y

echo -e "\n💻 3. Installation des outils de base (Git, C/C++, Java, Node.js, SQL)..."
sudo dnf install git cmake nodejs postgresql postgresql-server java-latest-openjdk-devel -y
sudo dnf group install "Development Tools" "C Development Tools and Libraries" -y

echo -e "\n🐍 4. Installation de Python et Python 3.12 (Pour Keras/ML)..."
sudo dnf install python3 python3-pip python3-devel python3-virtualenv python3.12 -y

echo -e "\n📝 5. Installation de LaTeX (Version intermédiaire)..."
sudo dnf install texlive-scheme-medium -y

echo -e "\n🐳 6. Installation et configuration de Docker..."
sudo dnf install dnf-plugins-core -y
sudo dnf config-manager addrepo --from-repofile=https://download.docker.com/linux/fedora/docker-ce.repo
sudo dnf install docker-ce docker-ce-cli containerd.io docker-buildx-plugin docker-compose-plugin -y
sudo systemctl start docker
sudo systemctl enable docker

echo -e "\n🔐 7. Ajout de l'utilisateur aux groupes (Docker et Dialout)..."
# \$USER correspond à ton utilisateur courant (celui qui lance le script)
sudo usermod -aG docker $USER
sudo usermod -aG dialout $USER

echo -e "\n⚡ 8. Optimisations KDE (Désactivation de l'indexeur Baloo)..."
# Ceci empêche ton disque dur portable de saturer
balooctl suspend
balooctl disable

echo "========================================================"
echo "✅ Installation terminée avec succès !"
echo "⚠️  IMPORTANT : Tu dois REDÉMARRER la VM maintenant pour :"
echo "   - Appliquer tes nouveaux droits Docker/USB"
echo "   - Activer les pilotes d'affichage VMware"
echo "========================================================"