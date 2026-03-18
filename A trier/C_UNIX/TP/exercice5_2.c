#include <stdio.h>
#include <string.h>
#include <ctype.h>

char* toutEnMajuscules(char *texte) {
    int len = strlen(texte);
    for (int i = 0; i < len; i++) {
        texte[i] = toupper(texte[i]);
    }
    return texte;
}

char* premiereLettreMaj(char *texte) {
    int len = strlen(texte);
    int debutMot = 1;

    for (int i = 0; i < len; i++) {

        if (isspace(texte[i])) {
            debutMot = 1;
        } else {
            if (debutMot) {
                texte[i] = toupper(texte[i]);
                debutMot = 0;
            } else {
                texte[i] = tolower(texte[i]);
            }
        }
    }
    return texte;
}

int main() {

    char texte[200];

    printf("Entrez un texte : ");
    fgets(texte, sizeof(texte), stdin);

    printf("Tout en majuscules : %s\n", toutEnMajuscules(texte));

    printf("Entrez un autre texte : ");
    fgets(texte, sizeof(texte), stdin);

    printf("Première lettre en majuscule : %s\n", premiereLettreMaj(texte));

    return 0;

}