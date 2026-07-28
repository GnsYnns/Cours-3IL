#pragma once

typedef struct maillon {
    int valeur;
    struct maillon* suivant;
} maillonChaine;

typedef struct {
    maillonChaine* ptEntree;
    int nbElements;
} listeChaineeCirculaire;

listeChaineeCirculaire* creerListeChaineeCirculaire();
void ajouter(listeChaineeCirculaire* liste, int valeur);
void afficher(listeChaineeCirculaire* liste);
void retirer(listeChaineeCirculaire* liste, int valeur);
