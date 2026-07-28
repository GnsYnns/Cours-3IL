#pragma once

#include "maillonUnidirectionnel.h"

typedef struct {
    maillonUnidirectionnel* premier;
} listeSimplementChainee;

listeSimplementChainee* creerListeChainee();
void ajouterEnTete(listeSimplementChainee* liste, void* pDonnee);
void retirer(listeSimplementChainee* liste, void* pDonnee);
void supprimerListeChainee(listeSimplementChainee* liste);
