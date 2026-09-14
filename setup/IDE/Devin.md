# 🚀 Installation de Devin (IDE) sur Fedora KDE

Ce guide explique comment installer l'IDE Devin sur Fedora KDE.

## Méthode recommandée : dépôt DNF

> Cette méthode est automatisée par le script [post-install-fedora.sh](../VM/post-install-fedora.sh) (étape 8).
> L'avantage : l'IDE se met à jour automatiquement avec `dnf upgrade`.

Importer la clé de signature et ajouter le dépôt :

```bash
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
```

Puis installer :

```bash
sudo dnf check-update
sudo dnf install -y devin-desktop
```