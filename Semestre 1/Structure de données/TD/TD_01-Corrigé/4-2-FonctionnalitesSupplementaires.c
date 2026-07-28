# include "4-2-arbreBinaire.h"

#include<stdio.h>

int main() {
    int valeurs[] = {7, 12, 8, 3, 12, -2, -2, 14, -7, 5};
    arbreBinaire* arbre = creerArbreBinaire(&valeurs[0],
                                            creerArbreBinaire(&valeurs[1],
                                                                creerArbreBinaire(&valeurs[3], NULL, NULL),
                                                                creerArbreBinaire(&valeurs[4],
                                                                                    creerArbreBinaire(&valeurs[7], NULL, NULL),
                                                                                    creerArbreBinaire(&valeurs[8], NULL, NULL)
                                                                                    )
                                                                ),
                                            creerArbreBinaire(&valeurs[2],
                                                                creerArbreBinaire(&valeurs[5],
                                                                                    creerArbreBinaire(&valeurs[9], NULL, NULL),
                                                                                    NULL
                                                                                    ),
                                                                creerArbreBinaire(&valeurs[6], NULL, NULL)
                                                                )
                                            );
    printf("profondeur de l'arbre : %d\n", profondeur(arbre));
    if(estParfait(arbre)) {
        printf("c'est un arbre binaire parfait\n");
    } else {
        printf("ce n'est pas un arbre binaire parfait\n");
    }
    afficherArbreBinaire(arbre, 'd');
    supprimerArbreBinaire(arbre);
    return 0;
}