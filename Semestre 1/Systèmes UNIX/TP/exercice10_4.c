#include <stdio.h>
#include <stdlib.h>

typedef struct {
    int valeur;
    int freq;
} Occurrence;

int main(int argc, char *argv[]) {
    if (argc != 2) {
        fprintf(stderr, "Usage : %s fichier\n", argv[0]);
        return EXIT_FAILURE;
    }

    FILE *f = fopen(argv[1], "r");
    if (!f) {
        perror("Erreur d'ouverture du fichier");
        return EXIT_FAILURE;
    }

    Occurrence tab[1000];
    int count = 0;
    int x;

    while (fscanf(f, "%d", &x) == 1) {
        int found = 0;

        for (int i = 0; i < count; i++) {
            if (tab[i].valeur == x) {
                tab[i].freq++;
                found = 1;
                break;
            }
        }

        if (!found) {
            tab[count].valeur = x;
            tab[count].freq = 1;
            count++;
        }
    }

    fclose(f);

    int maxFreq = 0;
    for (int i = 0; i < count; i++) {
        if (tab[i].freq > maxFreq)
            maxFreq = tab[i].freq;
    }

    printf("Les nombres apparaissant le plus souvent (%d fois) : ", maxFreq);
    for (int i = 0; i < count; i++) {
        if (tab[i].freq == maxFreq)
            printf("%d ", tab[i].valeur);
    }
    printf("\n");

    return EXIT_SUCCESS;
}
