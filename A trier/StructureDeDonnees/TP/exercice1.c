#include <stdio.h>
#include <stdlib.h>
#include <string.h>

// 1. Définition du maillon (caractère)
typedef struct MaillonChar {
    char lettre;
    struct MaillonChar* suivant;
} MaillonChar;

// Fonction utilitaire pour ajouter un caractère à la fin de la liste
void ajouter_fin_char(MaillonChar** tete, char c) {
    MaillonChar* nouveau = malloc(sizeof(MaillonChar));
    nouveau->lettre = c;
    nouveau->suivant = NULL;

    if (*tete == NULL) {
        *tete = nouveau;
    } else {
        MaillonChar* temp = *tete;
        while (temp->suivant != NULL) {
            temp = temp->suivant;
        }
        temp->suivant = nouveau;
    }
}

// Fonction pour afficher la liste
void afficher_liste_char(MaillonChar* tete) {
    MaillonChar* temp = tete;
    while (temp != NULL) {
        printf("%c", temp->lettre); // Affiche le caractère
        temp = temp->suivant;
    }
    printf("\n");
}

int main() {
    MaillonChar* maListe = NULL;
    char* message = "Hello World!";

    // Création de la liste en parcourant la chaîne
    for (int i = 0; i < strlen(message); i++) {
        ajouter_fin_char(&maListe, message[i]);
    }

    // Affichage
    printf("Contenu de la liste de caractères : ");
    afficher_liste_char(maListe);

    // Note : Dans un vrai programme, n'oubliez pas de libérer la mémoire (free) ici.
    return 0;
}