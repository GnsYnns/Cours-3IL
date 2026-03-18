#include "1-2-listeSimplementChaineeAvecTaille.h"
#include<stdlib.h>
#include<stdio.h>

listeSimplementChainee* creerListeChainee() {
    listeSimplementChainee* liste = malloc(sizeof(listeSimplementChainee));
    liste->nbElements = 0;
    liste->premier = NULL;
    return liste;
}

// privée
maillonUnidirectionnel* creerMaillon(void* pDonnee, maillonUnidirectionnel* suivant) {
    maillonUnidirectionnel* maillon = malloc(sizeof(maillonUnidirectionnel));
    maillon->pDonnee = pDonnee;
    maillon->suivant = suivant;
    return maillon;
}

void ajouterEnTete(listeSimplementChainee* liste, void* pDonnee) {
    liste->nbElements++;
    liste->premier = creerMaillon(pDonnee, liste->premier);
}

void retirer(listeSimplementChainee* liste, void* pDonnee) {
    if(liste->nbElements==0) {
        fprintf(stderr, "Element non trouvé\n");
    } else {
        maillonUnidirectionnel* courant = liste->premier;
        if(courant->pDonnee == pDonnee) { // si retrait du premier élément de la liste
            liste->premier = courant->suivant;
            free(courant);
            liste->nbElements--;
        } else {
            while(courant->suivant != NULL && courant->suivant->pDonnee != pDonnee) {
                courant = courant->suivant;
            }
            if(courant->suivant != NULL) { // si trouvé
                maillonUnidirectionnel* aSuppr = courant->suivant;
                courant->suivant = aSuppr->suivant;
                free(aSuppr);
                liste->nbElements--;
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