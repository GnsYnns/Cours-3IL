#pragma once
typedef struct arbreB {
    void* pDonnee;
    struct arbreB* eGauche;
    struct arbreB* eDroit;
} arbreBinaire;

arbreBinaire* creerArbreBinaire(void* pDonnee, arbreBinaire* eg, arbreBinaire* ed);
void supprimerArbreBinaire(arbreBinaire* arbre);