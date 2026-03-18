#include <stdio.h>

int main() {

    int valeur_a, valeur_b;
    int valeur_suite = 0;

    printf("Saisissez la valeur du coefficient a : ");
    if (scanf("%d", &valeur_a) != 1) {
        printf("Erreur de saisie.\n");
        return 1;
    }

    printf("Saisissez la valeur du coefficient b : ");
    if (scanf("%d", &valeur_b) != 1) {
        printf("Erreur de saisie.\n");
        return 1;
    }

    printf("\nSuite définie par u_n = a*n + b\n\n");

    for(int i = 1; i <= 20; i++){
        valeur_suite = valeur_a * i + valeur_b;
        printf("u%d = %d * %d + %d = %d\n", i, valeur_a, i, valeur_b, valeur_suite);
    }

    return 0;
}
