#include "5-2-dijkstra.h"
#include<stdio.h>
#include<stdlib.h>

void afficherChemin(int origine, int provenance[], int position) {
    if(position != origine) {
        afficherChemin(origine, provenance, provenance[position]);
        printf(" -> %d", position);
    } else {
        printf("%d", origine);
    }
}

void dijkstra(graphe* graphe, int origine) {
    char* utilise = malloc(sizeof(char)*graphe->nbSommets);
    distance* distance = malloc(sizeof(distance)*graphe->nbSommets);
    int* provenance = malloc(sizeof(int)*graphe->nbSommets);

    // initialisation
    for(int i=0; i<graphe->nbSommets; i++) {
        utilise[i] = 0;
        if(i==origine) {
            distance[i].estInfinie = 0;
            distance[i].valeur = 0;
        } else {
            distance[i].estInfinie = 1;
        }
    }

    int numMinSommet = origine;
    do {
        // pour les voisins non visités
        maillonSommet* courant = graphe->voisins[numMinSommet];
        while(courant != NULL) {
            int nouvelleDistance = distance[numMinSommet].valeur+courant->distance;
            if(distance[courant->destination].estInfinie || distance[courant->destination].valeur > nouvelleDistance) {
                distance[courant->destination].estInfinie = 0;
                distance[courant->destination].valeur = nouvelleDistance;
                provenance[courant->destination] = numMinSommet;
            }
            courant = courant->suivant;
        }
        utilise[numMinSommet] = 1;
        // recherche du nouveau minimum pas encore utilisé
        numMinSommet = -1;
        for(int i=0; i<graphe->nbSommets; i++) {
            if(!utilise[i] && !distance[i].estInfinie && (numMinSommet == -1 || distance[i].valeur < distance[numMinSommet].valeur)) {
                numMinSommet = i;
            }
        }
    } while(numMinSommet != -1);

    for(int i=0; i<graphe->nbSommets; i++) {
        if(distance[i].estInfinie) {
            printf("%d n'est pas accessible\n", i);
        } else {
            printf("%d -> %d km : ", i, distance[i].valeur);
            afficherChemin(origine, provenance, i);
            printf("\n");
        }
    }

    free(utilise);
    free(distance);
    free(provenance);
}