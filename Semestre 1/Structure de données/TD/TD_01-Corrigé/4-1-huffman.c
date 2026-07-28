#include "4-1-huffman.h"

#include<stdio.h>
#include<stdlib.h>

#define RIEN '@'

arbreHuffman* creerArbreHuffmanSimple() {
    arbreHuffman* arbre = malloc(sizeof(arbreHuffman));
    arbre->caractere = RIEN;
    arbre->eg = malloc(sizeof(arbreHuffman));
    arbre->eg->caractere = RIEN;
    arbre->eg->eg = malloc(sizeof(arbreHuffman));
    arbre->eg->eg->caractere = 'n';
    arbre->eg->ed = malloc(sizeof(arbreHuffman));
    arbre->eg->ed->caractere = 'i';
    arbre->ed = malloc(sizeof(arbreHuffman));
    arbre->ed->caractere = 'e';
    return arbre;
}

void decoder(char* code, arbreHuffman* arbreDecodage) {
    int i=0;
    arbreHuffman* courant = arbreDecodage;
    while(code[i]!='\0') {
        if(code[i]=='0') {
            courant = courant->eg;
        } else {
            courant = courant->ed;
        }
        if(courant->caractere != RIEN) {
            printf("%c", courant->caractere);
            courant = arbreDecodage;
        }
        i++;
    }
    printf("\n");
}

maillonHuffman* creerMaillon(char caractre, maillonHuffman* suivant) {
    maillonHuffman* maillon = malloc(sizeof(maillonHuffman));
    maillon->arbre = malloc(sizeof(arbreHuffman));
    maillon->arbre->caractere = caractre;
    maillon->arbre->nbOcc = 1;
    maillon->suivant = suivant;
    return maillon;
}

void trier(maillonHuffman* liste) {
    maillonHuffman* debut = liste;
    maillonHuffman* min;
    maillonHuffman* courant;
    do {
        min = debut;
        courant = debut->suivant;
        while(courant != NULL) {
            if(courant->arbre->nbOcc < min->arbre->nbOcc) {
                min = courant;
            }
            courant = courant->suivant;
        }
        if(debut != min) {
            arbreHuffman* tmp = debut->arbre;
            debut->arbre = min->arbre;
            min->arbre = tmp;
        }
        debut = debut->suivant;
    } while(debut!=NULL);
}

void afficherArbreBinaireNiveau(arbreHuffman* arbre, char niveau) {
    if(arbre != NULL) {
        afficherArbreBinaireNiveau(arbre->ed, niveau+1);
        for(char i=0; i<niveau; i++) printf("      ");
        printf("%c (%hhd)\n", arbre->caractere, arbre->nbOcc);
        afficherArbreBinaireNiveau(arbre->eg, niveau+1);
    }
}

void afficherListe(maillonHuffman* liste) {
    while(liste != NULL) {
        printf("%c -> %hhd\n", liste->arbre->caractere, liste->arbre->nbOcc);
        liste = liste->suivant;
    }
}

arbreHuffman* creerArbreHuffman(char* texte) {
    maillonHuffman* liste = creerMaillon('\0', NULL);
    int i=0;
    maillonHuffman* courant;
    while(texte[i]!='\0') {
        courant = liste;
        while(courant->arbre->caractere != texte[i] && courant->suivant != NULL) {
            courant = courant->suivant;
        }
        if(courant->arbre->caractere == texte[i]) {
            courant->arbre->nbOcc++;
        } else {
            liste = creerMaillon(texte[i], liste);
        }
        i++;
    }
    afficherListe(liste);
    trier(liste);
    printf("----\n");
    afficherListe(liste);
    maillonHuffman* premier;
    maillonHuffman* second;
    arbreHuffman* nouveau;
    while(liste != NULL) {
        premier = liste;
        second = liste->suivant;
        nouveau = malloc(sizeof(arbreHuffman));
        nouveau->eg = premier->arbre;
        nouveau->ed = second->arbre;
        nouveau->nbOcc = premier->arbre->nbOcc + second->arbre->nbOcc;
        nouveau->caractere = RIEN;
        liste = second->suivant;
        free(premier);
        premier = liste;
        if(liste != NULL) {
            second->arbre = nouveau;
            if(premier->arbre->nbOcc >= nouveau->nbOcc) {
                liste = second;
                second->suivant = premier;
            } else {
                while(premier->suivant != NULL && premier->suivant->arbre->nbOcc < nouveau->nbOcc) {
                    premier = premier->suivant;
                }
                second->suivant = premier->suivant;
                premier->suivant = second;
            }
        }
    }
    free(second);
    afficherArbreBinaireNiveau(nouveau, 0);
    return nouveau;
}