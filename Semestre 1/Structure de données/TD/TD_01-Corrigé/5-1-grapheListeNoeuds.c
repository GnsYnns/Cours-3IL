#include "5-1-grapheListeNoeuds.h"

#include<stdlib.h>
#include<stdio.h>

graphe* creerGraphe(int nbSommets) {
    graphe* graphe = malloc(sizeof(graphe));
    graphe->nbSommets = nbSommets;
    graphe->voisins = malloc(sizeof(maillonSommet*)*nbSommets);
    for(int i=0; i<nbSommets; i++) {
        graphe->voisins[i] = NULL;
    }
    return graphe;
}

void ajouterArete(graphe* graphe, int origine, int destination, int distance) {
    maillonSommet* nouveauVoisin = malloc(sizeof(maillonSommet));
    nouveauVoisin->destination = destination;
    nouveauVoisin->distance = distance;
    nouveauVoisin->suivant = graphe->voisins[origine];
    graphe->voisins[origine] = nouveauVoisin;
}

void supprimerMaillonEtSuivants(maillonSommet* maillon) {
    if(maillon != NULL) {
        supprimerMaillonEtSuivants(maillon->suivant);
        free(maillon);
    }
}

void afficherAretes(graphe* graphe) {
    for(int i=0; i<graphe->nbSommets; i++) {
        printf("%d -> ", i);
        if(graphe->voisins[i] == NULL) {
            printf("/\n");
        } else {
            maillonSommet* courant = graphe->voisins[i];
            printf("{%d (%d)", courant->destination, courant->distance);
            courant = courant->suivant;
            while(courant != NULL) {
                printf("; %d (%d)", courant->destination, courant->distance);
                courant = courant->suivant;
            }
            printf("}\n");
        }
    }
}

void supprimerGraphe(graphe* graphe) {
    for(int i=0; i<graphe->nbSommets; i++) {
        supprimerMaillonEtSuivants(graphe->voisins[i]);
    }
    free(graphe->voisins);
    free(graphe);
}