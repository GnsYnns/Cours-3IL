#include <stdio.h>

int main(void) {
    // Init var
    int n;
    int altitudes[100];
    int temps_trajet = 0;

    // Récupération
    do {
        printf("Entrez le nombre d'altitudes (max 100) : ");
        scanf("%d", &n);
    } while (n < 1 || n > 100);

    for (int i = 0; i < n; i++) {
        printf("Altitude %d : ", i + 1);
        scanf("%d", &altitudes[i]);

        if (i == 0) {
            // Première altitude : pas de dénivelé à calculer
            continue;
        } else {
            int denivelle_etape = altitudes[i] - altitudes[i - 1];
            if (denivelle_etape < 0) {
                temps_trajet += -denivelle_etape;         // descente
            } else {
                temps_trajet += denivelle_etape * 2;      // montée
            }
        }
    }

    // Affichage
    printf("\nVous avez saisi :\n");
    for (int i = 0; i < n; i++) {
        printf("Altitude %d = %d\n", i + 1, altitudes[i]);
    }

    printf("Au total, l'alpiniste met %d minutes.\n", temps_trajet);

    return 0;
}
