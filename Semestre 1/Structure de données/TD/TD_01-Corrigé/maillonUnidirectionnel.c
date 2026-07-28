#include "maillonUnidirectionnel.h"

#include<stdlib.h>

maillonUnidirectionnel* creerMaillon(void* pDonnee, maillonUnidirectionnel* suivant) {
    maillonUnidirectionnel* maillon = malloc(sizeof(maillonUnidirectionnel));
    maillon->pDonnee = pDonnee;
    maillon->suivant = suivant;
    return maillon;
}