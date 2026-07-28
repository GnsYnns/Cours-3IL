#include "pileTab.h"

#include<stdio.h>

int main() {
    char a = 'A';
    char b = 'B';
    char c = 'C';
    pileTab* pile = creerPile();
    empiler(pile, &c);
    printf("Empilement de %c\n", c);
    empiler(pile, &b);
    printf("Empilement de %c\n", b);
    empiler(pile, &a);
    printf("Empilement de %c\n", a);

    void* recup;
    recup = depiler(pile);
    if(recup != NULL) { printf("Dépilement de %c\n", *(char*)recup); }
    recup = depiler(pile);
    if(recup != NULL) { printf("Dépilement de %c\n", *(char*)recup); }
    recup = depiler(pile);
    if(recup != NULL) { printf("Dépilement de %c\n", *(char*)recup); }
    recup = depiler(pile);
    if(recup != NULL) { printf("Dépilement de %c\n", *(char*)recup); }
    recup = depiler(pile);
    if(recup != NULL) { printf("Dépilement de %c\n", *(char*)recup); }
    
    empiler(pile, &b);
    printf("Empilement de %c\n", b);
    empiler(pile, &a);
    printf("Empilement de %c\n", a);

    supprimerPile(pile);
    
    return 0;
}