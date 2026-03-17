#pragma once

#include "maillonUnidirectionnel.h"

typedef struct {
    maillonUnidirectionnel* haut;
} pile;

pile* creerPile();
void empiler(pile* pile, void* pDonnee);
void* depiler(pile* pile);
void supprimerPile(pile* pile);