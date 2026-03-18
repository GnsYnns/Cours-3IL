#pragma once

typedef struct maillon {
    int valeur;
    struct maillon* suivant;
} maillonValeur;

typedef struct {
    maillonValeur* premier;
} listeChaineeTriee;

listeChaineeTriee* creerListeChainee();
void ajouter(listeChaineeTriee* liste, int valeur);
void supprimerListeChainee(listeChaineeTriee* liste);