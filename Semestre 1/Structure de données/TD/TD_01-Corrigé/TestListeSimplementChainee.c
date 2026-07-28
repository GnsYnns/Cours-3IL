#include "listeSimplementChainee.h"
#include<stdio.h>

void afficherListeChar(listeSimplementChainee* liste) {
    maillonUnidirectionnel* courant = liste->premier;
    while (courant != NULL) {
        printf("%c\n", *((char*)courant->pDonnee));
        courant = courant->suivant;
    }
}

int main() {
    char a = 'A';
    char b = 'B';
    char c = 'C';
    listeSimplementChainee* liste = creerListeChainee();
    ajouterEnTete(liste, &c);
    ajouterEnTete(liste, &b);
    ajouterEnTete(liste, &a);
    afficherListeChar(liste);
    printf("retrait\n");
    retirer(liste, &b);
    retirer(liste, &a);
    retirer(liste, &c);
    retirer(liste, &b);
    ajouterEnTete(liste, &a);
    retirer(liste, &a);
    afficherListeChar(liste);
    supprimerListeChainee(liste);
    return 0;
}