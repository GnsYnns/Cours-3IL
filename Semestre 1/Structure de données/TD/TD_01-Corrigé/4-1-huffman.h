#pragma once

typedef struct arbreH {
    char caractere;
    char nbOcc;
    struct arbreH* eg;
    struct arbreH* ed;
} arbreHuffman;

typedef struct maillon {
    arbreHuffman* arbre;
    struct maillon* suivant;
} maillonHuffman;

arbreHuffman* creerArbreHuffmanSimple();
arbreHuffman* creerArbreHuffman(char* texte);
void decoder(char* code, arbreHuffman* arbreDecodage);