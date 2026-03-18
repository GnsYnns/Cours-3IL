#include "pile.h"
#include<stdlib.h>
#include<stdio.h>

pile* creerPile() {
    pile* pile = malloc(sizeof(pile));
    pile->haut = NULL;
    return pile;
}

void empiler(pile* pile, void* pDonnee) {
    pile->haut = creerMaillon(pDonnee, pile->haut);
}

void* depiler(pile* pile) {
    if(pile->haut == NULL) {
        fprintf(stderr, "La pile est vide !\n");
        return NULL;
    }
    maillonUnidirectionnel* ancienHaut = pile->haut;
    void* pDonnee = ancienHaut->pDonnee;
    pile->haut = ancienHaut->suivant;
    free(ancienHaut);
    return pDonnee;
}

void supprimerPile(pile* pile) {
    while(pile->haut != NULL) {
        depiler(pile);
    }
    free(pile);
}