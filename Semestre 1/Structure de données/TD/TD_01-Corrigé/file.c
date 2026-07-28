#include "file.h"
#include<stdlib.h>
#include<stdio.h>

file* creerFile() {
    file* file = malloc(sizeof(file));
    file->tete = NULL;
    file->queue = NULL;
    return file;
}

void enfiler(file* file, void* pDonnee) {
    maillonUnidirectionnel* nouveau = creerMaillon(pDonnee, NULL);
    if(file->tete == NULL) {
        file->tete = nouveau;
    } else {
        file->queue->suivant = nouveau;
    }
    file->queue = nouveau;
}

void* defiler(file* file) {
    if(file->tete == NULL) {
        fprintf(stderr, "La file est vide !\n");
        return NULL;
    }
    maillonUnidirectionnel* ancienneTete = file->tete;
    void* pDonnee = ancienneTete->pDonnee;
    file->tete = ancienneTete->suivant;
    free(ancienneTete);
    return pDonnee;
}

void supprimerFile(file* file) {
    while(file->tete != NULL) {
        defiler(file);
    }
    free(file);
}