#include <stdio.h>

int main() {

    short op1;
    short op2;
    char ope;
    short result;

    printf("Saisissez le premier opérande : \n");
    scanf(" %hd", &op1);

    printf("Saisissez l'opérateur (+ ou -) : \n");
    scanf(" %c", &ope);

    printf("Saisissez le second opérande : \n");
    scanf(" %hd", &op2);

    switch (ope)
    {
        case '+':
            result = op1 + op2;
            break;

        case '-':
            result = op1 - op2;
            break;

        default:
            printf("Opérateur non reconnu.\n");
            return 1;
    }

    printf("%hd %c %hd = %hd\n", op1, ope, op2, result);

    return 0;
}
