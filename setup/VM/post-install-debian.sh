#!/bin/bash

# Demander le mot de passe sudo dès le début pour ne pas être interrompu
sudo -v

echo "========================================================"
echo "🚀 Démarrage du script de post-installation Debian"
echo "========================================================"

# Détection automatique de KDE (variable de session ou présence de plasmashell)
detect_kde() {
    case "${XDG_CURRENT_DESKTOP:-}" in
        *KDE*|*kde*) return 0 ;;
    esac
    [ -n "${KDE_FULL_SESSION:-}" ] && return 0
    command -v plasmashell > /dev/null 2>&1 && return 0
    return 1
}

# Pose une question oui/non. Usage : ask_yn "Question ?" <défaut:o|n>
ask_yn() {
    local prompt="[o/N]"
    [ "$2" = "o" ] && prompt="[O/n]"
    local answer
    read -rp "$1 $prompt " answer
    answer=${answer:-$2}
    [[ "$answer" =~ ^[oOyY]$ ]]
}

echo -e "\n⚙️  Quelques questions avant de commencer :"
if detect_kde; then
    ask_yn "Environnement KDE détecté. Appliquer les optimisations KDE (désactivation de Baloo) ?" o && KDE_OPT=true || KDE_OPT=false
else
    ask_yn "Es-tu sur KDE (optimisations Baloo) ?" n && KDE_OPT=true || KDE_OPT=false
fi
ask_yn "Veux-tu installer Docker ?" o && INSTALL_DOCKER=true || INSTALL_DOCKER=false
ask_yn "Veux-tu installer Devin Desktop ?" o && INSTALL_DEVIN=true || INSTALL_DEVIN=false

echo -e "\n📦 1. Mise à jour complète du système (APT)..."
sudo apt update
sudo apt upgrade -y

echo -e "\n🖥️  2. Installation des pilotes VMware (Fluidité et presse-papier)..."
sudo apt install open-vm-tools-desktop -y

echo -e "\n💻 3. Installation des outils de base (Git, C/C++, Java, Node.js, SQL)..."
# Sur Debian, le paquet "postgresql" installe aussi le serveur (initialisé et démarré automatiquement)
sudo apt install git cmake nodejs postgresql -y
# OpenJDK 25 s'il est dispo (trixie/sid), sinon le JDK par défaut de la distribution
sudo apt install openjdk-25-jdk -y || sudo apt install default-jdk -y
# update-alternatives est configuré automatiquement, pas besoin de le régler à la main
sudo apt install build-essential -y

echo -e "\n🐍 4. Installation de Python 3.13 (Pour Keras/TensorFlow)..."
# python3.13 est la version par défaut sur trixie ; repli sur la version distro si indisponible
sudo apt install python3.13 python3.13-venv python3.13-dev python3-pip -y || \
    sudo apt install python3 python3-pip python3-dev python3-venv -y

echo -e "\n📝 5. Installation de LaTeX (Version intermédiaire)..."
# Le métapaquet "texlive" correspond environ au scheme-medium de Fedora
sudo apt install texlive -y

if [ "$INSTALL_DOCKER" = true ]; then
    echo -e "\n🐳 6. Installation et configuration de Docker (dépôt officiel)..."
    sudo apt install ca-certificates curl -y
    sudo install -m 0755 -d /etc/apt/keyrings
    sudo curl -fsSL https://download.docker.com/linux/debian/gpg -o /etc/apt/keyrings/docker.asc
    sudo chmod a+r /etc/apt/keyrings/docker.asc
    echo "deb [arch=$(dpkg --print-architecture) signed-by=/etc/apt/keyrings/docker.asc] https://download.docker.com/linux/debian $(. /etc/os-release && echo "$VERSION_CODENAME") stable" | sudo tee /etc/apt/sources.list.d/docker.list > /dev/null
    sudo apt update
    sudo apt install docker-ce docker-ce-cli containerd.io docker-buildx-plugin docker-compose-plugin -y
    # Le service docker est démarré et activé automatiquement par le paquet
    sudo systemctl enable --now docker
else
    echo -e "\n� 6. Installation de Docker ignorée."
fi

echo -e "\n�🔐 7. Ajout de l'utilisateur aux groupes (Dialout, et Docker si installé)..."
# \$USER correspond à ton utilisateur courant (celui qui lance le script)
sudo usermod -aG dialout $USER
[ "$INSTALL_DOCKER" = true ] && sudo usermod -aG docker $USER

if [ "$INSTALL_DEVIN" = true ]; then
    echo -e "\n🧠 8. Installation de Devin Desktop (IDE) via le dépôt officiel..."
    sudo apt-get install wget gpg -y
    wget -qO- "https://windsurf-stable.codeiumdata.com/wVxQEIWkwPUEAGf3/windsurf.gpg" | gpg --dearmor > windsurf-stable.gpg
    sudo install -D -o root -g root -m 644 windsurf-stable.gpg /etc/apt/keyrings/windsurf-stable.gpg
    echo "deb [arch=amd64 signed-by=/etc/apt/keyrings/windsurf-stable.gpg] https://windsurf-stable.codeiumdata.com/wVxQEIWkwPUEAGf3/apt stable main" | sudo tee /etc/apt/sources.list.d/windsurf.list > /dev/null
    rm -f windsurf-stable.gpg
    sudo apt install apt-transport-https -y
    sudo apt update
    sudo apt install -y devin-desktop
else
    echo -e "\n🧠 8. Installation de Devin Desktop ignorée."
fi

if [ "$KDE_OPT" = true ]; then
    echo -e "\n⚡ 9. Optimisations KDE (Désactivation de l'indexeur Baloo)..."
    # Ceci empêche ton disque dur portable de saturer
    # Sous Plasma 6 la commande s'appelle balooctl6 (balooctl sous Plasma 5)
    BALOOCTL=$(command -v balooctl6 || command -v balooctl || true)
    if [ -n "$BALOOCTL" ]; then
        $BALOOCTL suspend
        $BALOOCTL disable
    else
        echo "Baloo non installé, étape ignorée."
    fi
else
    echo -e "\n⚡ 9. Optimisations KDE ignorées."
fi

echo "========================================================"
echo "✅ Installation terminée avec succès !"
echo "⚠️  IMPORTANT : Tu dois REDÉMARRER la VM maintenant pour :"
echo "   - Appliquer tes nouveaux droits Docker/USB"
echo "   - Activer les pilotes d'affichage VMware"
echo "========================================================"
