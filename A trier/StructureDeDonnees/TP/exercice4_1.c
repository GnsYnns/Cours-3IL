#include "arbreBinaire.h"
#include<stdlib.h>
#include<stdio.h>
#include<stdbool.h>
arbreBinaire* creerArbreBinaire(void* pDonnee, arbreBinaire* eg, arbreBinaire* ed) {
    arbreBinaire* arbre = malloc(sizeof(arbreBinaire));
    arbre->pDonnee = pDonnee;
    arbre->eGauche = eg;
    arbre->eDroit = ed;
    return arbre;
}

void supprimerArbreBinaire(arbreBinaire* arbre) {
    if (arbre == NULL) {
        return;
    }
    supprimerArbreBinaire(arbre->eGauche);
    supprimerArbreBinaire(arbre->eDroit);
    free(arbre);
}

int search_depth(arbreBinaire* arbre) {
    if (arbre == NULL) {
        return 0;
    }
    int left_depth = search_depth(arbre->eGauche);
    int right_depth = search_depth(arbre->eDroit);
    return (left_depth > right_depth ? left_depth : right_depth) + 1;
}

bool isPerfectBinaryTree(arbreBinaire* arbre) {
    if (arbre == NULL) {
        return true;
    }
    int left_depth = search_depth(arbre->eGauche);
    int right_depth = search_depth(arbre->eDroit);
    if (left_depth != right_depth) {
        return false;
    }
    return isPerfectBinaryTree(arbre->eGauche) && isPerfectBinaryTree(arbre->eDroit);
}

void print_arbre_rec(arbreBinaire* arbre, int espace) {
    if (arbre == NULL) {
        return;
    }

    espace += 5;
    print_arbre_rec(arbre->eDroit, espace);
    for (int i = 5; i < espace; i++) {
        printf(" ");
    }

    printf("%ld\n", (long)arbre->pDonnee);
    print_arbre_rec(arbre->eGauche, espace);
}

void print_arbre(arbreBinaire* arbre) {
    printf("\nAffichage de l'arbre :\n");
    print_arbre_rec(arbre, 0);
    printf("\n");
}


int main() {
    arbreBinaire* arbre = creerArbreBinaire((void*)1, creerArbreBinaire((void*)2, creerArbreBinaire((void*)5, creerArbreBinaire((void*)6, NULL, NULL), creerArbreBinaire((void*)7, NULL, NULL)), NULL), creerArbreBinaire((void*)3, creerArbreBinaire((void*)4, NULL, NULL), NULL));
    printf("Profondeur de l'arbre : %d\n", search_depth(arbre));
    printf("Est-ce que l'arbre est parfait ? %s\n", isPerfectBinaryTree(arbre) ? "Oui" : "Non");
    print_arbre(arbre);
    supprimerArbreBinaire(arbre);
    return 0;
}