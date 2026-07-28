#pragma once

typedef struct maillon {
    unsigned char taille;
    struct maillon* suivant;
} maillonUnidirectionnel;

typedef struct {
    char* nom;
    maillonUnidirectionnel* haut;
    char nbDisques;
} tour;

tour* creerTour(unsigned char hauteur, char* nom);
char empiler(tour* tour, maillonUnidirectionnel* maillon);
maillonUnidirectionnel* depiler(tour* tour);
void supprimerTour(tour* tour);
void deplacerDisque(tour* origine, tour* destination);
void afficher(tour* tour, unsigned char max);
char estVide(tour* tour);