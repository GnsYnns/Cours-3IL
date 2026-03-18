#include "1-4-listeDoublementChainee.h"

#include<stdio.h>

int main() {
    char a = 'A';
    char b = 'B';
    char c = 'C';
    listeDoublementChainee* liste = creerListeChainee();
    ajouterEnTete(liste, &c);
    ajouterEnTete(liste, &b);
    ajouterEnTete(liste, &a);

    printf("Parcours en avant :\n");
    maillonBidirectionnel* courant = liste->premier;
    while (courant != NULL) {
        printf("%c\n", *((char*)courant->pDonnee));
        courant = courant->suivant;
    }

    printf("Parcours en arrière :\n");
    courant = liste->dernier;
    while (courant != NULL) {
        printf("%c\n", *((char*)courant->pDonnee));
        courant = courant->precedent;
    }

    printf("retrait %c\n", b);
    retirer(liste, &b);

    printf("Parcours en avant :\n");
    courant = liste->premier;
    while (courant != NULL) {
        printf("%c\n", *((char*)courant->pDonnee));
        courant = courant->suivant;
    }

    printf("Parcours en arrière :\n");
    courant = liste->dernier;
    while (courant != NULL) {
        printf("%c\n", *((char*)courant->pDonnee));
        courant = courant->precedent;
    }

    printf("retrait %c\n", c);
    retirer(liste, &c);
    printf("Parcours en avant :\n");
    courant = liste->premier;
    while (courant != NULL) {
        printf("%c\n", *((char*)courant->pDonnee));
        courant = courant->suivant;
    }

    printf("Parcours en arrière :\n");
    courant = liste->dernier;
    while (courant != NULL) {
        printf("%c\n", *((char*)courant->pDonnee));
        courant = courant->precedent;
    }

    printf("retrait %c\n", a);
    retirer(liste, &a);
    printf("Parcours en avant :\n");
    courant = liste->premier;
    while (courant != NULL) {
        printf("%c\n", *((char*)courant->pDonnee));
        courant = courant->suivant;
    }

    printf("Parcours en arrière :\n");
    courant = liste->dernier;
    while (courant != NULL) {
        printf("%c\n", *((char*)courant->pDonnee));
        courant = courant->precedent;
    }

    printf("retrait %c (non présent)\n", b);
    retirer(liste, &b);
    printf("Parcours en avant :\n");
    courant = liste->premier;
    while (courant != NULL) {
        printf("%c\n", *((char*)courant->pDonnee));
        courant = courant->suivant;
    }

    printf("Parcours en arrière :\n");
    courant = liste->dernier;
    while (courant != NULL) {
        printf("%c\n", *((char*)courant->pDonnee));
        courant = courant->precedent;
    }

    printf("ajout de %c\n", a);
    ajouterEnTete(liste, &a);
    printf("Parcours en avant :\n");
    courant = liste->premier;
    while (courant != NULL) {
        printf("%c\n", *((char*)courant->pDonnee));
        courant = courant->suivant;
    }

    printf("Parcours en arrière :\n");
    courant = liste->dernier;
    while (courant != NULL) {
        printf("%c\n", *((char*)courant->pDonnee));
        courant = courant->precedent;
    }

    printf("retrait %c\n", a);
    retirer(liste, &a);
    printf("Parcours en avant :\n");
    courant = liste->premier;
    while (courant != NULL) {
        printf("%c\n", *((char*)courant->pDonnee));
        courant = courant->suivant;
    }

    printf("Parcours en arrière :\n");
    courant = liste->dernier;
    while (courant != NULL) {
        printf("%c\n", *((char*)courant->pDonnee));
        courant = courant->precedent;
    }

    supprimerListeChainee(liste);
    
    return 0;
}