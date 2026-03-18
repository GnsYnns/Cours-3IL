#include<stdio.h>
#include<string.h>

void afficherTableau(int t[], int taille) {
    for (int i = 0; i < taille; i++) {
        printf("%d ", t[i]);
    }
    printf("\n");
}

int main() {

    int tableau[10] = {1, 2, 4, 8, 16, 32, 64, 128, 256, 512};
    int premiers[10] = {2, 3, 5, 7, 11, 13, 17, 19, 23, 29};

    printf("Avant copie : ");
    afficherTableau(tableau, 10);

    memcpy(tableau, premiers, 10 * sizeof(int));

    printf("Après copie : ");
    afficherTableau(tableau, 10);

    return 0;
}