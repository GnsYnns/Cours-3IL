#include "listeSimplementChainee.h"
#include "pile.h"

#include<stdio.h>
#include<stdlib.h>
#include<time.h>

typedef struct {
    char* typeChamp;
    char taille;
    char debut;
} champ;

char* const TYPES[] =    {"char",       "short",       "int",       "long",      "long long",        "unsigned char",       "unsigned short",      "unsigned int",        "unsigned long",       "unsigned long long",       "float",       "double",       "void*"      };
const size_t TAILLES[] = {sizeof(char), sizeof(short), sizeof(int), sizeof(long), sizeof(long long), sizeof(unsigned char), sizeof(unsigned short), sizeof(unsigned int), sizeof(unsigned long), sizeof(unsigned long long), sizeof(float), sizeof(double), sizeof(void*)};
const char NB_TYPES = 13;

void ajouterChamp(champ* champCourant, pile* pile, listeSimplementChainee* liste, int* adresse, size_t* tailleMax, size_t* tailleStructMin) {
    *tailleStructMin += champCourant->taille;
    if(champCourant->taille > *tailleMax) {
        *tailleMax = champCourant->taille;
    }
    if(*adresse%champCourant->taille!=0) {
        champ* padding = malloc(sizeof(champ));
        padding->typeChamp = "padding";
        padding->debut = *adresse;
        padding->taille = champCourant->taille - *adresse%champCourant->taille;
        printf("padding de %d\n", padding->taille);
        *adresse += padding->taille;
        empiler(pile, padding);
    }
    champCourant->debut = *adresse;
    *adresse += champCourant->taille;
    empiler(pile, champCourant);
    retirer(liste, champCourant);
}

void afficherMaillon(maillonUnidirectionnel* courant) {
    if(courant->suivant != NULL) {
        afficherMaillon(courant->suivant);
    }
    champ* champ = courant->pDonnee;
    printf("%-20s %-6d %3d-%-3d\n", champ->typeChamp, champ->taille, champ->debut, champ->debut+champ->taille-1);
}

void afficherPile(pile* p) {
    printf("%-20s %-6s %-7s\n", "champ", "taille", "adresse");
    printf("-------------------- ------ -------\n");
    if(p->haut!=NULL) {
        afficherMaillon(p->haut);
    }
}

int main() {
    srand(time(NULL));
    char nbElem = rand()%6+2;
    listeSimplementChainee* liste = creerListeChainee();
    char alea;
    for(char c=0; c<nbElem; c++) {
        champ* champ = malloc(sizeof(champ));
        alea = rand()%NB_TYPES;
        champ->typeChamp = TYPES[alea];
        champ->taille = TAILLES[alea];
        ajouterEnTete(liste, champ);
    }

    maillonUnidirectionnel* courant;
    pile* pile = creerPile();
    int adresse = 0;
    size_t tailleMax = 0;
    size_t tailleStructMin = 0;
    for(char c=0; c<nbElem-1; c++) {
        courant = liste->premier;
        char b='a';
        while (courant != NULL) {
            champ* champ = courant->pDonnee;
            printf("%c - %s %u octet%s\n", b, champ->typeChamp, champ->taille, champ->taille>1?"s":"");
            courant = courant->suivant;
            b++;
        }

        printf("Saisissez le champ à ajouter à la structure\n");
        scanf(" %c", &b);
        courant = liste->premier;
        while(b>'a') {
            b--;
            courant = courant->suivant;
        }
        champ* champCourant = courant->pDonnee;
        ajouterChamp(champCourant, pile, liste, &adresse, &tailleMax, &tailleStructMin);
    }
    ajouterChamp(liste->premier->pDonnee, pile, liste, &adresse, &tailleMax, &tailleStructMin);
    if(adresse%tailleMax!=0) {
        champ* padding = malloc(sizeof(champ));
        padding->typeChamp = "padding";
        padding->debut = adresse;
        padding->taille = tailleMax - adresse%tailleMax;
        adresse += padding->taille;
        empiler(pile, padding);
    }

    afficherPile(pile);
    if(tailleStructMin%tailleMax!=0) {
        tailleStructMin += tailleMax - tailleStructMin%tailleMax;
    }
    if(adresse == tailleStructMin) {
        printf("Félicitation c'est optimal en espace !\n");
    } else {
        printf("Votre structure a une taille de %d octets alors qu'il est possible de la réaliser en %d octets\n", adresse, tailleStructMin);
    }
    
    supprimerListeChainee(liste);
    supprimerPile(pile);

    return 0;
}