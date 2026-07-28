#include "2-3-tourHanoi.h"
#include<stdlib.h>
#include<stdio.h>

tour* creerTour(unsigned char hauteur, char* nom) {
    tour* tour = malloc(sizeof(tour));
    tour->nom = nom;
    tour->haut = NULL;
    tour->nbDisques = 0;
    for(unsigned char i=hauteur; i>0; i--) {
        maillonUnidirectionnel* maillon = malloc(sizeof(maillonUnidirectionnel));
        maillon->taille = i;
        empiler(tour, maillon);
    }
    return tour;
}

char empiler(tour* tour, maillonUnidirectionnel* maillon) {
    if(tour->haut != NULL && tour->haut->taille <= maillon->taille) {
        fprintf(stderr, "Impossible de positionner un disque de diamètre suppérieur à celui sur cette tour\n");
        return 0;
    }
    tour->nbDisques++;
    maillon->suivant = tour->haut;
    tour->haut = maillon;
    return 1;
}

maillonUnidirectionnel* depiler(tour* tour) {
    if(tour->haut == NULL) {
        fprintf(stderr, "La tour est vide\n");
        return NULL;
    }
    tour->nbDisques--;
    maillonUnidirectionnel* ancienHaut = tour->haut;
    tour->haut = ancienHaut->suivant;
    return ancienHaut;
}

void deplacerDisque(tour* origine, tour* destination) {
    maillonUnidirectionnel* disque = depiler(origine);
    if(disque != NULL) {
        if(!empiler(destination, disque)) {
            empiler(origine, disque);
        }
    }
}

void supprimerTour(tour* tour) {
    while(tour->haut != NULL) {
        free(depiler(tour));
    }
    free(tour);
}

void afficher(tour* tour, unsigned char max) {
    printf("*** tour %s ***\n", tour->nom);
    maillonUnidirectionnel* courant = tour->haut;
    for(unsigned char i=0; i<max-tour->nbDisques; i++) {
        for(unsigned char j=0; j<max; j++) { printf(" "); }
        printf("|\n");
    }
    while(courant != NULL) {
        for(unsigned char i=0; i<max-courant->taille; i++) { printf(" "); }
        for(unsigned char i=0; i<courant->taille; i++) { printf("="); }
        printf("|");
        for(unsigned char i=0; i<courant->taille; i++) { printf("="); }
        printf("\n");
        courant = courant->suivant;
    }
    for(unsigned char i=0; i<2*max+1; i++) { printf("_"); }
    printf("\n\n");
}

char estVide(tour* tour) {
    return tour->nbDisques == 0;
}