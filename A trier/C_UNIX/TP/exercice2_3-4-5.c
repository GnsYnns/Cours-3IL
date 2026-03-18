#include<stdio.h>
int main() {

    //Init var
    long entree;
    int op1, op2, res;
    char operateur;

    //Recuperation et traitement
    scanf(" %d %c %d", &op1, &operateur, &op2);

    //Traitement 
    switch (operateur)
    {
        case '/':
            if(op2!=0)
                res = op1 / op2;
            break;

        case '*':
            res = op1 * op2;
            break;

        case '+':
            res = op1 + op2;
            break;

        case '-':
            res = op1 - op2;
            break;

        default:
            printf("Opérateur non reconnu.\n");
            return 1;
    }

    //Affichage resultat
    printf("%d %c %d = %d\n", op1, operateur, op2, res);
    return 0;

}