#include "1-4-listeDoublementChainee.h"

#include<stdio.h>
#include<stdlib.h>

listeDoublementChainee* creerListeChainee() {
    listeDoublementChainee* liste = malloc(sizeof(listeDoublementChainee));
    liste->premier = NULL;
    liste->dernier = NULL;
    return liste;
}

// privée
maillonBidirectionnel* creerMaillon(void* pDonnee, maillonBidirectionnel* precedent, maillonBidirectionnel* suivant) {
    maillonBidirectionnel* maillon = malloc(sizeof(maillonBidirectionnel));
    maillon->pDonnee = pDonnee;
    maillon->suivant = suivant;
    return maillon;
}

void ajouterEnTete(listeDoublementChainee* liste, void* pDonnee) {
    liste->premier = creerMaillon(pDonnee, NULL, liste->premier);
    if(liste->premier->suivant != NULL) {
        liste->premier->suivant->precedent = liste->premier;
    } else {
        liste->dernier = liste->premier;
    }
}

void retirer(listeDoublementChainee* liste, void* pDonnee) {
    if(liste->premier==NULL) { // si liste vide
        fprintf(stderr, "Element non trouvé\n");
    } else {
        maillonBidirectionnel* courant = liste->premier;
        while(courant != NULL && courant->pDonnee != pDonnee) {
            courant = courant->suivant;
        }
        if(courant != NULL) { // si trouvé
            if(liste->premier == courant) { // si retrait du premier élément de la liste
                liste->premier = courant->suivant;
                if(liste->premier != NULL) {
                    liste->premier->precedent = NULL;
                } else { // et aussi le dernier donc l'unique élément
                    liste->dernier = NULL;
                }
            } else if(liste->dernier == courant) { // si retrait du dernier élément de la liste
                liste->dernier = courant->precedent;
                courant->precedent->suivant = NULL;
            } else {
                courant->precedent->suivant = courant->suivant;
                courant->suivant->precedent = courant->precedent;
            }
            free(courant);
        } else {
            fprintf(stderr, "Element non trouvé\n");
        }
    }
}

void supprimerListeChainee(listeDoublementChainee* liste) {
    maillonBidirectionnel* courant = liste->premier;
    maillonBidirectionnel* aSuppr;
    while(courant != NULL) {
        aSuppr = courant;
        courant = courant->suivant;
        free(aSuppr);
    }
    free(liste);
}