#include "arbreBinaire.h"

#include<stdlib.h>
#include<stdio.h>

arbreBinaire* creerArbreBinaire(void* pDonnee, arbreBinaire* eGauche, arbreBinaire* eDroit) {
    arbreBinaire* arbre = malloc(sizeof(arbreBinaire));
    arbre->pDonnee = pDonnee;
    arbre->eGauche = eGauche;
    arbre->eDroit = eDroit;
    return arbre;
}

void supprimerArbreBinaire(arbreBinaire* arbre) {
    if(arbre->eGauche) supprimerArbreBinaire(arbre->eGauche);
    if(arbre->eDroit) supprimerArbreBinaire(arbre->eDroit);
    free(arbre);
}