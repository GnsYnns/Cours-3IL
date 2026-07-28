#pragma once

typedef struct maillon {
    void* pDonnee;
    struct maillon* precedent;
    struct maillon* suivant;
} maillonBidirectionnel;

typedef struct {
    maillonBidirectionnel* premier;
    maillonBidirectionnel* dernier;
} listeDoublementChainee;

listeDoublementChainee* creerListeChainee();
void ajouterEnTete(listeDoublementChainee* liste, void* pDonnee);
void retirer(listeDoublementChainee* liste, void* pDonnee);
void supprimerListeChainee(listeDoublementChainee* liste);