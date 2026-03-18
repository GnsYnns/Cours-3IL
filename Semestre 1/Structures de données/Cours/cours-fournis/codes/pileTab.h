#pragma once

typedef struct {
    void** pDonnees;
    int capacite;
    int sommet;
} pileTab;

pileTab* creerPile();
void empiler(pileTab* pile, void* pDonnee);
void* depiler(pileTab* pile);
void supprimerPile(pileTab* pile);