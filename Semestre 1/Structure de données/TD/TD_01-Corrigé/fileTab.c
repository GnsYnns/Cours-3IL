#include "fileTab.h"

#include<stdlib.h>
#include<stdio.h>

fileTab* creerFile() {
    fileTab* file = malloc(sizeof(fileTab));
    file->capacite = 2;
    file->pDonnees = malloc(sizeof(void*)*file->capacite);
    file->tete = -1;
    file->queue = 0;
}

void enfiler(fileTab* file, void* pDonnee) {
    if(file->tete == file->queue) { // file pleine
        int ancienneCapacite = file->capacite;
        file->capacite *= 2;
        printf("augmentation de la capacité de la file à %d\n", file->capacite);
        file->pDonnees = realloc(file->pDonnees, sizeof(void*)*file->capacite);
        for(int i=0; i<file->tete; i++) {
            file->pDonnees[i+ancienneCapacite] = file->pDonnees[i];
        }
        file->queue += ancienneCapacite;
    }
    if(file->tete == -1) { // file vide
        file->tete = 0;
        file->queue = 0;
    }
    file->pDonnees[file->queue] = pDonnee;
    file->queue = (file->queue+1)%file->capacite;
}

void* defiler(fileTab* file) {
    if(file->tete == -1) {
        fprintf(stderr, "La file est vide !\n");
        return NULL;
    }
    void* pDonnee = file->pDonnees[file->tete];
    file->tete = (file->tete+1)%file->capacite;
    if(file->tete==file->queue) { // défilement du dernier élément
        file->tete = -1;
        file->queue = 0;
    }
    return pDonnee;
}

void supprimerFile(fileTab* file) {
    free(file->pDonnees);
    free(file);
}