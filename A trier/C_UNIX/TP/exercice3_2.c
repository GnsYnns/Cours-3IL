#include <stdio.h>
#include <string.h>
#include <ctype.h>

int main() {
    // Variables
    char mdp[100];
    int nb_elem, nb_chiffre = 0, nb_min = 0, nb_maj = 0, nb_sp = 0;
    int colonne = 0;     
    int ligne = 0;
    const char* quality[10][5] = {
        {"Mauvais", "Mauvais", "Mauvais", "Mauvais", "Mauvais"},
        {"Mauvais", "Mauvais", "Mauvais", "Trop simple", "Trop simple"},
        {"Mauvais", "Mauvais", "Trop simple", "Trop simple", "Trop simple"},
        {"Mauvais", "Trop simple", "Trop simple", "Trop simple", "Trop simple"},
        {"Mauvais", "Trop simple", "Trop simple", "Simple", "Simple"},
        {"Trop simple", "Trop simple", "Simple", "Simple", "Simple"},
        {"Trop simple", "Simple", "Simple", "Bon", "Bon"},
        {"Trop simple", "Simple", "Bon", "Bon", "Bon"},
        {"Trop simple", "Simple", "Bon", "Bon", "Très bon"},
        {"Trop simple", "Bon", "Bon", "Très bon", "Très bon"}
    };
    // Entrée
    printf("Entrez le mot de passe à tester: ");
    scanf("%99s", mdp);
    // Traitement
    nb_elem = strlen(mdp);
    for (int i = 0; i < nb_elem; i++) {

        if (isdigit(mdp[i]))
            nb_chiffre++;
        else if (isupper(mdp[i]))
            nb_maj++;
        else if (islower(mdp[i]))
            nb_min++;
        else if (ispunct(mdp[i]))
            nb_sp++;
    }
    // Détermination de la qualité
    if (nb_chiffre == nb_elem)
        colonne = 0;
    else if (nb_min + nb_maj == nb_elem && (nb_min == 0 || nb_maj == 0))
        colonne = 1;
    else if (nb_min + nb_maj == nb_elem && nb_min > 0 && nb_maj > 0)
        colonne = 2;
    else if (nb_sp == 0 && nb_chiffre > 0 && (nb_min + nb_maj) > 0)
        colonne = 3;
    else
        colonne = 4;
    if (nb_elem <= 5) ligne = 0;
    else if (nb_elem >= 14) ligne = 9;
    else ligne = nb_elem - 6 + 1;
    // Affichage
    printf(
        "Il y a %d caractères dont\n"
        "- %d chiffre(s)\n"
        "- %d minuscule(s)\n"
        "- %d majuscule(s)\n"
        "- %d caractère(s) spécial(aux)\n"
        "Qualité du mot de passe : %s\n",
        nb_elem, nb_chiffre, nb_min, nb_maj, nb_sp, quality[ligne][colonne]
    );
    return 0;
}
