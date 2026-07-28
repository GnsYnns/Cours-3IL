#include "4-4-arbreBinaireDeRecherche.h"

#include<stdio.h>
#include<stdlib.h>
#include<time.h>

int main() {
    arbreBinaireDeRecherche* abr = creerArbreBinaireDeRecherche();
    srand(time(NULL));
    float v;
    for(char i=0; i<10; i++) {
        v = (float)rand()/RAND_MAX * 200 - 100;
        printf("ajout de %6.2f\n", v);
        ajouterValeur(abr, v);
    }
    if(rechercherValeur(abr, v)) {
        printf("La dernière valeur ajoutée a bien été trouvée !\n");
    } else {
        printf("PROBLEME !!! La dernière valeur ajoutée n'a pas été retrouvée !!!\n");
    }
    if(rechercherValeur(abr, 10)) {
        printf("La valeur 10 est présente\n");
    } else {
        printf("La valeur 10 n'est pas présente\n");
    }
    afficherArbreBinaireDeRecherche(abr);
    printf("suppression de la dernière valeur ajoutée (%6.2f)\n", v);
    supprimerValeur(abr, v);
    afficherArbreBinaireDeRecherche(abr);
    printf("min retiré : %6.2f\n", supprimerPlusPetiteValeur(abr));
    afficherArbreBinaireDeRecherche(abr);
    supprimerArbreBinaireDeRecherche(abr);
    return 0;
}