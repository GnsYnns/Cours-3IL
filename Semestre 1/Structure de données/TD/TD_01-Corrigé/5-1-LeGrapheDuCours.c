#include "5-1-grapheListeNoeuds.h"

#include <stdio.h>

int main() {
    graphe* graphe = creerGraphe(10);
    ajouterArete(graphe, 0, 1, 5);
    ajouterArete(graphe, 0, 2, 2);
    ajouterArete(graphe, 1, 5, 2);
    ajouterArete(graphe, 3, 0, 2);
    ajouterArete(graphe, 3, 5, 2);
    ajouterArete(graphe, 4, 2, 2);
    ajouterArete(graphe, 4, 6, 2);
    ajouterArete(graphe, 4, 7, 4);
    ajouterArete(graphe, 7, 5, 6);
    ajouterArete(graphe, 9, 8, 2);

    afficherAretes(graphe);

    supprimerGraphe(graphe);
    return 0;
}