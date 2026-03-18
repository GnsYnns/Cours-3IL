#include <stdio.h>

int main() {

    short diviseur;
    short dividende;
    short quotient;
    short reste;

    printf("Saisissez le dividende\n");
    scanf("%hd", &dividende);

    printf("Saisissez le diviseur\n");
    scanf("%hd", &diviseur);

    if (diviseur == 0) {
        printf("Erreur : division par zéro !\n");
        return 1;
    }

    quotient = dividende / diviseur;
    reste = dividende % diviseur;

    printf("%hd / %hd = quotient %hd et reste %hd\n",
           dividende, diviseur, quotient, reste);

    return 0;
}
