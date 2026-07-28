#include<stdlib.h>
#include "1-3-listeChaineeTriee.h"

listeChaineeTriee* creerListeChainee() {
    listeChaineeTriee* liste = malloc(sizeof(listeChaineeTriee));
    liste->premier = NULL;
}

// privée
maillonValeur* creerMaillon(int valeur, maillonValeur* suivant) {
    maillonValeur* maillon = malloc(sizeof(maillonValeur));
    maillon->valeur = valeur;
    maillon->suivant = suivant;
    return maillon;
}

void ajouter(listeChaineeTriee* liste, int valeur) {
    maillonValeur* courant = liste->premier;
    if(courant == NULL || courant->valeur >= valeur) {
        liste->premier = creerMaillon(valeur, liste->premier);
    } else {
        while(courant->suivant != NULL && courant->suivant->valeur < valeur) {
            courant = courant->suivant;
        }
        courant->suivant = creerMaillon(valeur, courant->suivant);
    }
}

void supprimerListeChainee(listeChaineeTriee* liste) {
    maillonValeur* courant = liste->premier;
    maillonValeur* aSuppr;
    while(courant != NULL) {
        aSuppr = courant;
        courant = courant->suivant;
        free(aSuppr);
    }
    free(liste);
}
