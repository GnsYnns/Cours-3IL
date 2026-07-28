#pragma once

#include "maillonUnidirectionnel.h"

typedef struct {
    maillonUnidirectionnel* queue;
    maillonUnidirectionnel* tete;
} file;

file* creerFile();
void enfiler(file* file, void* pDonnee);
void* defiler(file* file);
void supprimerFile(file* file);