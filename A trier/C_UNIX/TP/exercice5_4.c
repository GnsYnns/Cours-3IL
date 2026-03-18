#include<stdio.h>

int main() {
    int n;
    int i, j, k;
    int valeurs[100];        // au max 100 valeurs
    int maxOcc = 0;          // nombre max d'occurrences d'un bloc de 4
    int nbBlocs;             // nombre total de blocs possibles (n - 3)

    // Saisie du nombre de valeurs
    printf("Nombre de valeurs (max 100) : ");
    if (scanf("%d", &n) != 1 || n < 0 || n > 100) {
        printf("Erreur de saisie pour n.\n");
        return 1;
    }

    // Saisie des valeurs
    printf("Entrez les %d valeurs (<= 100) :\n", n);
    for (i = 0; i < n; i++) {
        if (scanf("%d", &valeurs[i]) != 1) {
            printf("Erreur de saisie pour les valeurs.\n");
            return 1;
        }
    }

    // S'il y a moins de 4 valeurs, aucun bloc de 4 n'existe
    if (n < 4) {
        printf("0\n");
        return 0;
    }

    nbBlocs = n - 3;  // nombre de blocs de 4 possibles

    // Pour chaque bloc de départ i, on compte combien de fois il apparaît
    for (i = 0; i < nbBlocs; i++) {
        int occ = 0;
        // Comparer le bloc commençant en i avec tous les blocs commençant en j
        for (j = 0; j < nbBlocs; j++) {
            int identique = 1;
            // Comparer les 4 éléments
            for (k = 0; k < 4; k++) {
                if (valeurs[i + k] != valeurs[j + k]) {
                    identique = 0;
                    break;
                }
            }
            if (identique) {
                occ++;
            }
        }
        // Mettre à jour le maximum d'occurrences trouvé
        if (occ > maxOcc) {
            maxOcc = occ;
        }
    }

    // Affichage du nombre maximal d’occurrence d’un même bloc de 4 nombres successifs
    printf("%d\n", maxOcc);

    return 0;
}
