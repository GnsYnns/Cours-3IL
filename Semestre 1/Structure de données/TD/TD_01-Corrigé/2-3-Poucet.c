#include <stdio.h>
#include "pile.h"

int main() {
    char dir;
    pile* p = creerPile();
    char n='N', e='E', s='S', o='O';
    printf("Entrez les directions successives suivies\n");
    printf("N - vers le Nord\n");
    printf("E - vers l'Est\n");
    printf("S - vers le Sud\n");
    printf("O - vers l'Ouest\n");
    printf("R - Revenir à mon point de départ\n");
    do {
        scanf(" %c", &dir);
        switch (dir) {
        case 'N':
            empiler(p, &s);
            break;
        case 'E':
            empiler(p, &o);
            break;
        case 'S':
            empiler(p, &n);
            break;
        case 'O':
            empiler(p, &e);
            break;
        case 'R':
            void* recup = depiler(p);
            while(recup != NULL) {
                printf("Allez vers ");
                switch (*(char*)recup) {
                case 'N':
                    printf("le Nord\n");
                    break;
                case 'E':
                    printf("l'Est\n");
                    break;
                case 'S':
                    printf("le Sud\n");
                    break;
                case 'O':
                    printf("l'Ouest\n");
                    break;
                }
                recup = depiler(p);
            }
            break;
        default:
            fprintf(stderr, "Saisie incorrecte !\n");
            break;
        }
    } while(dir != 'R');
    printf("Vous êtes arrivé !\n");
    return 0;
}