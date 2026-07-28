#pragma once

typedef struct {
    char estInfinie;
    int valeur;
} distance;

typedef struct maillon {
    int destination;
    int distance;
    struct maillon* suivant;
} maillonSommet;

typedef struct {
    int nbSommets;
    maillonSommet** voisins;
} graphe;

graphe* creerGraphe(int nbSommets);
void ajouterArete(graphe* graphe, int origine, int destination, int distance);
void afficherAretes(graphe* graphe);
void supprimerGraphe(graphe* graphe);