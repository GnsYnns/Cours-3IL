#include "1-5-listeChaineeCirculaire.h"
#include <stdlib.h>
#include <stdio.h>

listeChaineeCirculaire* creerListeChaineeCirculaire() {
    listeChaineeCirculaire* liste = malloc(sizeof(listeChaineeCirculaire));
    liste->nbElements = 0;
    return liste;
}

maillonChaine* creerMailon(int valeur, maillonChaine* suivant) {
    maillonChaine* maillon = malloc(sizeof(maillonChaine));
    maillon->valeur = valeur;
    maillon->suivant = suivant;
}

void ajouter(listeChaineeCirculaire* liste, int valeur) {
    liste->nbElements++;
    if(liste->nbElements == 1) {
        liste->ptEntree = creerMailon(valeur, NULL);
        liste->ptEntree->suivant = liste->ptEntree;
    } else {
        maillonChaine* nouveau = creerMailon(valeur, liste->ptEntree->suivant);
        liste->ptEntree->suivant = nouveau;
        liste->ptEntree = nouveau;
    }
}

void afficher(listeChaineeCirculaire* liste) {
    if(liste->nbElements == 0) {
        printf("[vide]\n");
    } else {
        maillonChaine* courant = liste->ptEntree;
        for(int i=0; i<liste->nbElements; i++) {
            printf("%d, ", courant->valeur);
            courant = courant->suivant;
        }
        printf("...\n");
    }
}

void retirer(listeChaineeCirculaire* liste, int valeur) {
    if(liste->nbElements>0) {
        maillonChaine* courant = liste->ptEntree;
        int i=0;
        while(i<liste->nbElements && courant->suivant->valeur != valeur) {
            i++;
            courant = courant->suivant;
        }
        if(courant->suivant->valeur == valeur) {
            liste->nbElements--;
            if(liste->nbElements>0) {
                if(liste->ptEntree == courant->suivant) {
                    liste->ptEntree = courant;
                }
                maillonChaine* ancien = courant->suivant;
                courant->suivant = ancien->suivant;
                free(ancien);
            }
        }
    }
}