#include "arbreBinaire.h"

#include<stdio.h>
#include<stdlib.h>

void ajouterCaractère(arbreBinaire* arbre, char c, char code[]) {
    char i=0;
    arbreBinaire* courant = arbre;
    while(code[i] != '\0') {
        switch(code[i]) {
            case '.' :
                if(courant->eGauche == NULL) {
                    courant->eGauche = creerArbreBinaire(NULL, NULL, NULL);
                }
                courant = courant->eGauche;
                break;
            case '-' :
                if(courant->eDroit == NULL) {
                    courant->eDroit = creerArbreBinaire(NULL, NULL, NULL);
                }
                courant = courant->eDroit;
                break;
            default :
                fprintf(stderr, "Les symboles en Morse ne peuvent être que des points ou des traits\n");
                return;
        }
        i++;
    }
    if(courant->pDonnee != NULL) {
        fprintf(stderr, "Il y a déjà un caractère avec ce code !\n");
        return;
    }
    courant->pDonnee = malloc(sizeof(char));
    *(char *)courant->pDonnee = c;
}

int main() {
    char espace=' ';
    arbreBinaire* decodeMorse = creerArbreBinaire(&espace, NULL, NULL);
    ajouterCaractère(decodeMorse, 'a', ".-");
    ajouterCaractère(decodeMorse, 'b', "-...");
    ajouterCaractère(decodeMorse, 'c', "-.-.");
    ajouterCaractère(decodeMorse, 'd', "-..");
    ajouterCaractère(decodeMorse, 'e', ".");
    ajouterCaractère(decodeMorse, 'f', "..-.");
    ajouterCaractère(decodeMorse, 'g', "--.");
    ajouterCaractère(decodeMorse, 'h', "....");
    ajouterCaractère(decodeMorse, 'i', "..");
    ajouterCaractère(decodeMorse, 'j', ".---");
    ajouterCaractère(decodeMorse, 'k', "-.-");
    ajouterCaractère(decodeMorse, 'l', ".-..");
    ajouterCaractère(decodeMorse, 'm', "--");
    ajouterCaractère(decodeMorse, 'n', "-.");
    ajouterCaractère(decodeMorse, 'o', "---");
    ajouterCaractère(decodeMorse, 'p', ".--.");
    ajouterCaractère(decodeMorse, 'q', "--.-");
    ajouterCaractère(decodeMorse, 'r', ".-.");
    ajouterCaractère(decodeMorse, 's', "...");
    ajouterCaractère(decodeMorse, 't', "-");
    ajouterCaractère(decodeMorse, 'u', "..-");
    ajouterCaractère(decodeMorse, 'v', "...-");
    ajouterCaractère(decodeMorse, 'w', ".--");
    ajouterCaractère(decodeMorse, 'x', "-..-");
    ajouterCaractère(decodeMorse, 'y', "-.--");
    ajouterCaractère(decodeMorse, 'z', "--..");
    //afficherArbreBinaire(decodeMorse, 'c');
    char* message = "-.../---/-./.---/---/..-/.-.//-./.-/-./-/./...";
    int i=0;
    arbreBinaire* courant = decodeMorse;
    while(message[i] != '\0') {
        if(courant == NULL) {
            printf("#");
            while(message[i]!='\0' && message[i]!='/') {
                i++;
            }
        }
        switch(message[i]) {
            case '.' : courant = courant->eGauche; break;
            case '-' : courant = courant->eDroit; break;
            case '/' : printf("%c", *(char*)courant->pDonnee); courant = decodeMorse; break;
        }
        i++;
    }
    printf("%c\n", *(char*)courant->pDonnee);
    return 0;
}