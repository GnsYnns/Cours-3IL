#include "listeSimplementChainee.h"

#include<stdio.h>
#include<stdlib.h>

listeSimplementChainee* creerListeChainee() {
    listeSimplementChainee* liste = malloc(sizeof(listeSimplementChainee));
    liste->premier = NULL;
    return liste;
}

void ajouterEnTete(listeSimplementChainee* liste, void* pDonnee) {
    liste->premier = creerMaillon(pDonnee, liste->premier);
}

void retirer(listeSimplementChainee* liste, void* pDonnee) {
    if(liste->premier==NULL) {
        fprintf(stderr, "Element non trouvé\n");
    } else {
        maillonUnidirectionnel* courant = liste->premier;
        if(courant->pDonnee == pDonnee) { // si retrait du premier élément de la liste
            liste->premier = courant->suivant;
            free(courant);
        } else {
            while(courant->suivant != NULL && courant->suivant->pDonnee != pDonnee) {
                courant = courant->suivant;
            }
            if(courant->suivant != NULL) { // si trouvé
                maillonUnidirectionnel* aSuppr = courant->suivant;
                courant->suivant = aSuppr->suivant;
                free(aSuppr);
            } else {
                fprintf(stderr, "Element non trouvé\n");
            }
        }
    }
}

void supprimerListeChainee(listeSimplementChainee* liste) {
    maillonUnidirectionnel* courant = liste->premier;
    maillonUnidirectionnel* aSuppr;
    while(courant != NULL) {
        aSuppr = courant;
        courant = courant->suivant;
        free(aSuppr);
    }
    free(liste);
}