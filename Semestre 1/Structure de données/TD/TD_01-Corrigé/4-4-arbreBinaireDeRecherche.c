#include "4-4-arbreBinaireDeRecherche.h"

#include<stdio.h>
#include<stdlib.h>

arbreBinaireDeRecherche* creerArbreBinaireDeRecherche() {
    arbreBinaireDeRecherche* arbre = malloc(sizeof(arbreBinaireDeRecherche));
    arbre->plusPetites = NULL;
    arbre->plusGrandes = NULL;
    arbre->valeur = PAS_DE_VALEUR;
}

void ajouterValeur(arbreBinaireDeRecherche* arbre, float valeur) {
    if(arbre->valeur == PAS_DE_VALEUR) {
        arbre->valeur = valeur;
    } else if(valeur < arbre->valeur) {
        if(arbre->plusPetites == NULL) {
            arbre->plusPetites = creerArbreBinaireDeRecherche();
        }
        ajouterValeur(arbre->plusPetites, valeur);
    } else {
        if(arbre->plusGrandes == NULL) {
            arbre->plusGrandes = creerArbreBinaireDeRecherche();
        }
        ajouterValeur(arbre->plusGrandes, valeur);
    }
}
arbreBinaireDeRecherche* rechercherValeur(arbreBinaireDeRecherche* arbre, float valeur) {
    if(arbre == NULL || arbre->valeur == PAS_DE_VALEUR ) {
        return NULL;
    } else if(arbre->valeur == valeur) {
        return arbre;
    } else if(valeur < arbre->valeur) {
        return rechercherValeur(arbre->plusPetites, valeur);
    } else {
        return rechercherValeur(arbre->plusGrandes, valeur);
    }
}

float supprimerPlusPetiteValeur(arbreBinaireDeRecherche* arbre) {
    if(arbre == NULL) {
        return PAS_DE_VALEUR;
    }
    while(arbre->plusPetites != NULL && arbre->plusPetites->valeur != PAS_DE_VALEUR) {
        arbre = arbre->plusPetites;
    }
    float petite = arbre->valeur;
    arbre->valeur = PAS_DE_VALEUR;
    return petite;
}

void supprimerValeur(arbreBinaireDeRecherche* arbre, float valeur) {
    arbreBinaireDeRecherche* courant = rechercherValeur(arbre, valeur);
    if(courant != NULL) {
        if(courant->plusPetites == NULL) {
            if(courant->plusGrandes == NULL) {
                courant->valeur = PAS_DE_VALEUR;
            } else {
                arbreBinaireDeRecherche* aSuppr = courant->plusGrandes;
                courant->valeur = aSuppr->valeur;
                courant->plusPetites = aSuppr->plusPetites;
                courant->plusGrandes = aSuppr->plusGrandes;
                free(aSuppr);
            }
        } else {
            if(courant->plusGrandes == NULL) {
                arbreBinaireDeRecherche* aSuppr = courant->plusPetites;
                courant->valeur = aSuppr->valeur;
                courant->plusPetites = aSuppr->plusPetites;
                courant->plusGrandes = aSuppr->plusGrandes;
                free(aSuppr);
            } else {
                courant->valeur = supprimerPlusPetiteValeur(courant->plusGrandes);
            }
        }
    }
}

// privée
void afficherArbreBinaireDeRechercheRec(arbreBinaireDeRecherche* arbre) {
    if(arbre->plusPetites != NULL) {
        afficherArbreBinaireDeRechercheRec(arbre->plusPetites);
    }
    if(arbre->valeur != PAS_DE_VALEUR) {
        printf("%6.2f ", arbre->valeur);
    }
    if(arbre->plusGrandes != NULL) {
        afficherArbreBinaireDeRechercheRec(arbre->plusGrandes);
    }
}

void afficherArbreBinaireDeRecherche(arbreBinaireDeRecherche* arbre) {
    afficherArbreBinaireDeRechercheRec(arbre);
    printf("\n");
}

void supprimerArbreBinaireDeRecherche(arbreBinaireDeRecherche* arbre) {
    if(arbre != NULL) {
        supprimerArbreBinaireDeRecherche(arbre->plusPetites);
        supprimerArbreBinaireDeRecherche(arbre->plusGrandes);
        free(arbre);
    }
}