#include "1-2-listeSimplementChaineeAvecTaille.h"

#include<stdio.h>

int main() {
    char a = 'A';
    char b = 'B';
    char c = 'C';
    listeSimplementChainee* liste = creerListeChainee();
    printf("taille de la liste : %d\n", liste->nbElements);
    printf("Ajout de %c\n", c);
    ajouterEnTete(liste, &c);
    printf("taille de la liste : %d\n", liste->nbElements);
    printf("Ajout de %c\n", b);
    ajouterEnTete(liste, &b);
    printf("taille de la liste : %d\n", liste->nbElements);
    printf("Ajout de %c\n", a);
    ajouterEnTete(liste, &a);
    printf("taille de la liste : %d\n", liste->nbElements);

    maillonUnidirectionnel* courant = liste->premier;
    while (courant != NULL) {
        printf("%c\n", *((char*)courant->pDonnee));
        courant = courant->suivant;
    }

    printf("retrait de %c\n", b);
    retirer(liste, &b);
    printf("taille de la liste : %d\n", liste->nbElements);
    printf("retrait de %c (plus dans la liste)\n", b);
    retirer(liste, &b);
    printf("taille de la liste : %d\n", liste->nbElements);
    printf("retrait de %c\n", a);
    retirer(liste, &a);
    printf("taille de la liste : %d\n", liste->nbElements);
    printf("retrait de %c\n", c);
    retirer(liste, &c);
    printf("taille de la liste : %d\n", liste->nbElements);
    printf("retrait de %c (plus dans la liste)\n", b);
    retirer(liste, &b);
    printf("taille de la liste : %d\n", liste->nbElements);
    printf("Ajout de %c\n", a);
    ajouterEnTete(liste, &a);
    printf("taille de la liste : %d\n", liste->nbElements);
    printf("retrait de %c\n", a);
    retirer(liste, &a);
    printf("taille de la liste : %d\n", liste->nbElements);

    courant = liste->premier;
    while (courant != NULL) {
        printf("%c\n", *((char*)courant->pDonnee));
        courant = courant->suivant;
    }

    supprimerListeChainee(liste);
    
    return 0;
}