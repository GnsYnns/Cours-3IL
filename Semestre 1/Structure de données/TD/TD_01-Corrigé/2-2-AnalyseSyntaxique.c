#include "pile.h"

#include<stdio.h>

const char PARENTHESE_OUV = '(';
const char PARENTHESE_FER = ')';
const char CROCHET_OUV = '[';
const char CROCHET_FER = ']';
const char ACCOLADE_OUV = '{';
const char ACCOLADE_FER = '}';

int main(int argc, char* argv[]) {
    if(argc != 2) {
        fprintf(stderr, "usage : %s nom_fichier_à_analyser\n", argv[0]);
        return 1;
    }
    FILE* fichier = fopen(argv[1], "r");
    if(!fichier) {
        fprintf(stderr, "ouverture impossible du fichier %s\n", argv[1]);
        return 2;
    }
    pile* pile = creerPile();
    char c;
    void* recup;
    fscanf(fichier, " %c", &c);
    while(!feof(fichier)) {
        if(c == PARENTHESE_OUV) {
            empiler(pile, (void*)&PARENTHESE_OUV);
        } else if(c == CROCHET_OUV) {
            empiler(pile, (void*)&CROCHET_OUV);
        } else if(c == ACCOLADE_OUV) {
            empiler(pile, (void*)&ACCOLADE_OUV);
        } else if(c == PARENTHESE_FER) {
            recup = depiler(pile);
            if(!recup || recup != &PARENTHESE_OUV) {
                printf("Le fichier n'est pas bien formé\n");
                return 0;
            }
        } else if(c == CROCHET_FER) {
            recup = depiler(pile);
            if(!recup || recup != &CROCHET_OUV) {
                printf("Le fichier n'est pas bien formé\n");
                return 0;
            }
        } else if(c == ACCOLADE_FER) {
            recup = depiler(pile);
            if(!recup || recup != &ACCOLADE_OUV) {
                printf("Le fichier n'est pas bien formé\n");
                return 0;
            }
        }
        fscanf(fichier, " %c", &c);
    }
    fclose(fichier);
    if(pile->haut == NULL) {
        printf("Le fichier est bien formé\n");
    } else {
        printf("Le fichier n'est pas bien formé\n");
    }
    supprimerPile(pile);
    return 0;
}