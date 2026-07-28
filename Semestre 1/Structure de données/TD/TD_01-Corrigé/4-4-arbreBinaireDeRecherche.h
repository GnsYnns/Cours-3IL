#pragma once

#define PAS_DE_VALEUR 101

typedef struct abr {
    float valeur;
    struct abr* plusPetites;
    struct abr* plusGrandes;
} arbreBinaireDeRecherche;

arbreBinaireDeRecherche* creerArbreBinaireDeRecherche();
void ajouterValeur(arbreBinaireDeRecherche* arbre, float valeur);
arbreBinaireDeRecherche* rechercherValeur(arbreBinaireDeRecherche* arbre, float valeur);
float supprimerPlusPetiteValeur(arbreBinaireDeRecherche* arbre);
void supprimerValeur(arbreBinaireDeRecherche* arbre, float valeur);
void afficherArbreBinaireDeRecherche(arbreBinaireDeRecherche* arbre);
void supprimerArbreBinaireDeRecherche(arbreBinaireDeRecherche* arbre);