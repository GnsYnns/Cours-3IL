#pragma once

typedef struct maillon {
    void* pDonnee;
    struct maillon* suivant;
} maillonUnidirectionnel;

maillonUnidirectionnel* creerMaillon(void* pDonnee, maillonUnidirectionnel* suivant);