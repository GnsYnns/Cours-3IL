#!/bin/bash

echo "========================================================"
echo "📦 Installation des extensions pour Devin/Windsurf"
echo "========================================================"

# La commande CLI de ton IDE. 
# Si la commande "devin" ne marche pas, remplace par "code" ou "windsurf" selon l'alias créé par ton IDE.
CMD="windsurf --install-extension"

echo -e "\n🐍 Python & Machine Learning (Keras)"
$CMD ms-python.python
$CMD ms-toolsai.jupyter

echo -e "\n⚙️ C/C++"
# Tu as précisé utiliser clangd plutôt que l'extension C++ classique de Microsoft
$CMD llvm-vs-code-extensions.vscode-clangd
$CMD platformio.platformio-ide

echo -e "\n☕ Java"
$CMD vscjava.vscode-java-pack

echo -e "\n🌐 Web (React)"
$CMD dbaeumer.vscode-eslint
$CMD esbenp.prettier-vscode

echo -e "\n🗄️ Bases de données"
$CMD mtxr.sqltools
$CMD mongodb.mongodb-vscode

echo -e "\n🐳 DevOps & Robotique"
$CMD ms-azuretools.vscode-docker
$CMD ms-iot.vscode-ros

echo -e "\n📝 Rédaction"
$CMD james-yu.latex-workshop

echo "========================================================"
echo "✅ Toutes les extensions ont été installées avec succès !"
echo "========================================================"