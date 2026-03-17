#include "pileTab.h"

#include<stdlib.h>
#include<stdio.h>

pileTab* creerPile() {
    pileTab* pile = malloc(sizeof(pileTab));
    pile->capacite = 2;
    pile->pDonnees = malloc(sizeof(void*)*pile->capacite);
    pile->sommet = -1;
}

void empiler(pileTab* pile, void* pDonnee) {
    pile->sommet++;
    if(pile->sommet == pile->capacite) { // pile pleine
        pile->capacite *= 2;
        printf("augmentation de la capacité de la pile à %d\n", pile->capacite);
        pile->pDonnees = realloc(pile->pDonnees, sizeof(void*)*pile->capacite);
    }
    pile->pDonnees[pile->sommet] = pDonnee;
}

void* depiler(pileTab* pile) {
    if(pile->sommet == -1) {
        fprintf(stderr, "La pile est vide !\n");
        return NULL;
    }
    return pile->pDonnees[pile->sommet--];
}

void supprimerPile(pileTab* pile) {
    free(pile->pDonnees);
    free(pile);
}