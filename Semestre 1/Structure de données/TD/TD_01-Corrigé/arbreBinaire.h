#pragma once

typedef struct arbreB {
    void* pDonnee;
    struct arbreB* eGauche;
    struct arbreB* eDroit;    
} arbreBinaire;

arbreBinaire* creerArbreBinaire(void* pDonnee, arbreBinaire* eGauche, arbreBinaire* eDroit);
void supprimerArbreBinaire(arbreBinaire* arbre);