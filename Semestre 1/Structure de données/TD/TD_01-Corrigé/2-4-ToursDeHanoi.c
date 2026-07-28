#include "2-3-tourHanoi.h"

#include<stdio.h>

tour* choixTour(char* question, tour* tours[3]) {
    printf("%s\n", question);
    for(unsigned char i=0; i<3; i++) {
        printf("%hhu - %s\n", i+1, tours[i]->nom);
    }
    unsigned char rep;
    scanf(" %hhu", &rep);
    while(rep<1 || rep>3) {
        printf("saisie incorrecte ! Saisir une valeur comprise entre 1 et 3\n");
        scanf(" %hhu", &rep);
    }
    return tours[rep-1];
}

int main() {
    // paramétrage
    printf("hauteur de la tour pour le jeu ?\n");
    unsigned char hauteur;
    scanf(" %hhu", &hauteur);

    // initialisation
    tour* tours[3];
    tours[0] = creerTour(hauteur, "départ");
    tours[1] = creerTour(0, "intermédiaire");
    tours[2] = creerTour(0, "arrivée");

    // jeu
    do {
        afficher(tours[0], hauteur);
        afficher(tours[1], hauteur);
        afficher(tours[2], hauteur);
        printf("Déplacement\n");
        tour* origine = choixTour("Depuis la tour ?", tours);
        tour* destination = choixTour("Vers la tour ?", tours);
        deplacerDisque(origine, destination);
    } while(!estVide(tours[0]) || !estVide(tours[1]));
    afficher(tours[0], hauteur);
    afficher(tours[1], hauteur);
    afficher(tours[2], hauteur);
    printf("Félicitations !\n");

    // nettoyage
    supprimerTour(tours[0]);
    supprimerTour(tours[1]);
    supprimerTour(tours[2]);
    return 0;
}