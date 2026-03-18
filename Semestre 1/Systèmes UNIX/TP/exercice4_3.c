#include<stdio.h>
int main() {
    int res, op1, op2;
    char operateur;
    int saisie_valide;

    do {
        printf("Entrez une opération: ");
        scanf(" %d %c %d", &op1, &operateur, &op2);

        saisie_valide = 1;

        if (operateur == '/') {
            if (op2 == 0) {
                printf("Erreur : division par 0 impossible.\n");
                saisie_valide = 0;
            }
        }
        else if (operateur != '/') {
            printf("Erreur : opérateur inconnu.\n");
            saisie_valide = 0;
        }

    } while (!saisie_valide);

    switch(operateur) {
    //...
    case '/':
        res = op1 / op2; 
        break;
    }
    printf("%d %c %d = %d\n", op1, operateur, op2, res);
    return 0;
}
