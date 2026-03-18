#include <stdio.h>

int main() {

    int saisie;
    int nbEssai = 0;
    const int PWD = 1234;

    do {
        printf("Code carte bleue ?\n");
        scanf("%d", &saisie);
        nbEssai++;
    }
    while (saisie != PWD && nbEssai < 3);

    if (saisie == PWD)
        printf("Bon mot de passe\n");
    else
        printf("Carte confisquee\n");

    return 0;
}
