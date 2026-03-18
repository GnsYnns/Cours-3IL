#pragma once

typedef struct maillon {
    void* pDonnee;
    struct maillon* suivant;
} maillonUnidirectionnel;

typedef struct {
    int nbElements;
    maillonUnidirectionnel* premier;
} listeSimplementChainee;

listeSimplementChainee* creerListeChainee();
void ajouterEnTete(listeSimplementChainee* liste, void* pDonnee);
void retirer(listeSimplementChainee* liste, void* pDonnee);
void supprimerListeChainee(listeSimplementChainee* liste);