#include "4-2-arbreBinaire.h"

#include<stdlib.h>
#include<stdio.h>

int profondeur(arbreBinaire* arbre) {
    if(arbre == NULL) {
        return 0;
    } else {
        int g = profondeur(arbre->eGauche);
        int d = profondeur(arbre->eDroit);
        return g>d?g+1:d+1;
    }
}

int nbNoeuds(arbreBinaire* arbre) {
    if(arbre == NULL) {
        return 0;
    } else {
        return 1+nbNoeuds(arbre->eGauche)+nbNoeuds(arbre->eDroit);
    }
}

char estParfait(arbreBinaire* arbre) {
    int p = profondeur(arbre);
    int v = 1;
    for(int a=0; a<p; a++) {
        v*=p;
    }
    return v - 1 == nbNoeuds(arbre);
}

void afficherArbreBinaireNiveau(arbreBinaire* arbre, char niveau, char format[], char specifieur) {
    if(arbre != NULL) {
        afficherArbreBinaireNiveau(arbre->eDroit, niveau+1, format, specifieur);
        for(char i=0; i<niveau; i++) printf("   ");
        if(arbre->pDonnee == NULL) {
            printf("rien\n");
        } else {
            switch(specifieur) {
                case 'c' : printf(format, *((char *)arbre->pDonnee)); break;
                case 'd' : printf(format, *((int *)arbre->pDonnee)); break;
                default : printf("*\n"); break;
            }
        }
        afficherArbreBinaireNiveau(arbre->eGauche, niveau+1, format, specifieur);
    }
}

void afficherArbreBinaire(arbreBinaire* arbre, char specifieur) {
    char format[4];
    sprintf(format, "%%%c\n", specifieur);
    afficherArbreBinaireNiveau(arbre, 0, format, specifieur);
}