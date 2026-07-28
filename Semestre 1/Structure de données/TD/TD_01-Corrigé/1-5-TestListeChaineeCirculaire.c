#include "1-5-listeChaineeCirculaire.h"
#include<stdio.h>
#include<time.h>
#include<stdlib.h>

const int NB_VAL = 3;

int main() {
    listeChaineeCirculaire* liste = creerListeChaineeCirculaire();
    for(int i=1; i<=NB_VAL; i++) {
        ajouter(liste, i);
    }
    afficher(liste);

    srand(time(NULL));
    while(liste->nbElements>0) {
        int nb = rand()%NB_VAL+1;
        printf("tentative de retrait de %d\n", nb);
        retirer(liste, nb);
        afficher(liste);
    }
    return 0;
}