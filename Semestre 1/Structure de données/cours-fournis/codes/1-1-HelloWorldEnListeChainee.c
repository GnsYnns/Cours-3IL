#include "listeSimplementChainee.h"
#include<string.h>
#include<stdio.h>

int main() {
    char helloWorld[] = "Hello World! Bonjour tout le monde !";
    int i;

    // version caractères
    listeSimplementChainee* listeCar = creerListeChainee();
    for(i=strlen(helloWorld)-1; i>=0; i--) {
        ajouterEnTete(listeCar, &helloWorld[i]);
    }

    maillonUnidirectionnel* courant = listeCar->premier;
    while(courant != NULL) {
        printf("%c", *(char*)courant->pDonnee);
        courant = courant->suivant;
    }
    printf("\n");
    supprimerListeChainee(listeCar);

    // version chaînes de caractères
    listeSimplementChainee* listeChaine = creerListeChainee();
    for(i=strlen(helloWorld)-1; i>=0; i--) {
        if(helloWorld[i]==' ') {
            helloWorld[i]='\0';
            ajouterEnTete(listeChaine, helloWorld+i+1);
        }
    }
    ajouterEnTete(listeChaine, helloWorld);

    maillonUnidirectionnel* courant2 = listeChaine->premier;
    while(courant2 != NULL) {
        printf("%s ", courant2->pDonnee);
        courant2 = courant2->suivant;
    }
    printf("\n");
    supprimerListeChainee(listeChaine);
    
    return 0;
}