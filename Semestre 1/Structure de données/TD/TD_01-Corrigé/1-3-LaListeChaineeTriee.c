#include<stdlib.h>
#include<stdio.h>
#include<time.h>
#include "1-3-listeChaineeTriee.h"


int main() {
    srand(time(NULL));
    listeChaineeTriee* liste = creerListeChainee();
    maillonValeur* courant;
    for(int i=0; i<40; i++) {
        int v = rand()%199-99;
        printf("ajout de %d\n", v);
        ajouter(liste, v);
        courant = liste->premier;
        while(courant != NULL) {
            printf("%-4d", courant->valeur);
            courant = courant->suivant;
        }
        printf("\n");
    }
    supprimerListeChainee(liste);
    return 0;
}