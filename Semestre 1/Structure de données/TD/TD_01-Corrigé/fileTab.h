#pragma once

typedef struct {
    void** pDonnees;
    int capacite;
    int tete;
    int queue;
} fileTab;

fileTab* creerFile();
void enfiler(fileTab* file, void* pDonnee);
void* defiler(fileTab* file);
void supprimerFile(fileTab* file);