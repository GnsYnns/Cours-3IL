#!/bin/bash

# Demander le mot de passe sudo dès le début pour ne pas être interrompu
sudo -v

echo "========================================================"
echo "🚀 Démarrage du script de post-installation Fedora"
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

echo -e "\n📦 1. Mise à jour complète du système (DNF5)..."
sudo dnf upgrade --refresh -y

echo -e "\n🖥️  2. Installation des pilotes VMware (Fluidité et presse-papier)..."
sudo dnf install open-vm-tools-desktop -y

echo -e "\n💻 3. Installation des outils de base (Git, C/C++, Java, Node.js, SQL)..."
sudo dnf install git cmake nodejs postgresql postgresql-server java-25-openjdk-devel -y
sudo alternatives --set java /usr/lib/jvm/java-25-openjdk/bin/java
sudo alternatives --set javac /usr/lib/jvm/java-25-openjdk/bin/javac
sudo dnf group install "Development Tools" "C Development Tools and Libraries" -y

echo -e "\n🐍 4. Installation de Python et Python 3.12 (Pour Keras/ML)..."
sudo dnf install python3 python3-pip python3-devel python3-virtualenv python3.12 -y

echo -e "\n📝 5. Installation de LaTeX (Version intermédiaire)..."
sudo dnf install texlive-scheme-medium -y

if [ "$INSTALL_DOCKER" = true ]; then
    echo -e "\n🐳 6. Installation et configuration de Docker..."
    sudo dnf install dnf-plugins-core -y
    sudo dnf config-manager addrepo --from-repofile=https://download.docker.com/linux/fedora/docker-ce.repo
    sudo dnf install docker-ce docker-ce-cli containerd.io docker-buildx-plugin docker-compose-plugin -y
    sudo systemctl start docker
    sudo systemctl enable docker
else
    echo -e "\n� 6. Installation de Docker ignorée."
fi

echo -e "\n�🔐 7. Ajout de l'utilisateur aux groupes (Dialout, et Docker si installé)..."
# \$USER correspond à ton utilisateur courant (celui qui lance le script)
sudo usermod -aG dialout $USER
[ "$INSTALL_DOCKER" = true ] && sudo usermod -aG docker $USER

if [ "$INSTALL_DEVIN" = true ]; then
    echo -e "\n🧠 8. Installation de Devin Desktop (IDE) via le dépôt officiel..."
    sudo rpm --import https://windsurf-stable.codeiumdata.com/wVxQEIWkwPUEAGf3/yum/RPM-GPG-KEY-windsurf
    sudo tee /etc/yum.repos.d/windsurf.repo > /dev/null <<'EOF'
[windsurf]
name=Windsurf Repository
baseurl=https://windsurf-stable.codeiumdata.com/wVxQEIWkwPUEAGf3/yum/repo/
enabled=1
autorefresh=1
gpgcheck=1
metadata_expire=1h
gpgkey=https://windsurf-stable.codeiumdata.com/wVxQEIWkwPUEAGf3/yum/RPM-GPG-KEY-windsurf
EOF
    sudo dnf check-update || true
    sudo dnf install -y devin-desktop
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