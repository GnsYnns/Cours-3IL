#!/bin/bash

# Script d'initialisation du Semestre 2
# Crée la structure standardisée pour toutes les matières

echo "🔄 Initialisation du Semestre 2..."
echo ""

# Liste des matières du Semestre 2
matieres=(
    "Concepts orientés objets avancés"
    "Architectures micro-services"
    "Fondamentaux en sécurité informatique"
    "Réseaux TCP/IP"
    "Méthodes linéaires multivariées"
    "Théorie des graphes"
    "Optimisation"
    "Réseaux de neurones"
    "Anglais (S6)"
    "Economie d'entreprise"
    "Présentation juridique et institutionnelle"
    "Transition écologique et développement soutenable"
)

# Créer la structure pour chaque matière
for matiere in "${matieres[@]}"; do
    echo "📚 Création de la structure pour : $matiere"
    mkdir -p "Semestre 2/$matiere/Cours"
    mkdir -p "Semestre 2/$matiere/Aide_memoire"
    mkdir -p "Semestre 2/$matiere/Lecon"
done

# Supprimer le fichier placeholder Semestre2.md s'il existe
if [ -f "Semestre 2/Semestre2.md" ]; then
    rm "Semestre 2/Semestre2.md"
fi

echo ""
echo "✅ Structure du Semestre 2 créée avec succès !"
echo ""
echo "📁 Toutes les matières ont maintenant :"
echo "   • Dossier Cours (notes Markdown)"
echo "   • Dossier Aide_memoire (fiches LaTeX)"
echo "   • Dossier Lecon (sites web interactifs)"
