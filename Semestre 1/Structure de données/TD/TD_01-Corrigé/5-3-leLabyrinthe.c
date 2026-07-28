#include<stdio.h>
#include<stdlib.h>

char hauteur, largeur;
char sortieOk = 0;
char ligneDepart, colonneDepart, ligneArrivee, colonneArrivee;
char* labyrinthe;
char* visites;

const char NORD = 1;
const char SUD = 4;
const char EST = 2;
const char OUEST = 8;
const char DEPART = 16;

void afficherSolution(char ligne, char colonne) {
    if(visites[ligne*largeur+colonne] == NORD) {
            afficherSolution(ligne-1, colonne);
            printf("Sud\n");
    } else if(visites[ligne*largeur+colonne] == EST) {
            afficherSolution(ligne, colonne+1);
            printf("Ouest\n");
    } else if(visites[ligne*largeur+colonne] == SUD) {
            afficherSolution(ligne+1, colonne);
            printf("Nord\n");
    } else if(visites[ligne*largeur+colonne] == OUEST) {
            afficherSolution(ligne, colonne-1);
            printf("Est\n");
    }
}

void parcoursProfondeur(char ligne, char colonne, char provenance) {
    if(ligne<0 || colonne<0 || ligne>=hauteur || colonne>=largeur) {
        printf("En dehors du terrain de jeu...\n");
    } else if(visites[ligne*largeur+colonne] == 0) {
        visites[ligne*largeur+colonne] = provenance;
        if(ligne == ligneArrivee && colonne == colonneArrivee) {
            afficherSolution(ligne, colonne);
            sortieOk = 1;
        }
        if(!sortieOk && (labyrinthe[ligne*largeur+colonne]&NORD)==0) {
            parcoursProfondeur(ligne-1, colonne, SUD);
        }
        if(!sortieOk && (labyrinthe[ligne*largeur+colonne]&EST)==0) {
            parcoursProfondeur(ligne, colonne+1, OUEST);
        }
        if(!sortieOk && (labyrinthe[ligne*largeur+colonne]&SUD)==0) {
            parcoursProfondeur(ligne+1, colonne, NORD);
        }
        if(!sortieOk && (labyrinthe[ligne*largeur+colonne]&OUEST)==0) {
            parcoursProfondeur(ligne, colonne-1, EST);
        }
    }
}

int main() {
    FILE* fichierLab = fopen("5-2-labyrinthe2.txt", "r");
    if(!fichierLab) { fprintf(stderr, "Erreur ouverture fichier\n"); return 1;}
    fscanf(fichierLab, "hauteur( %hhd) largeur( %hhd) départ( %hhd; %hhd) arrivée( %hhd; %hhd)", &hauteur, &largeur, &ligneDepart, &colonneDepart, &ligneArrivee, &colonneArrivee);
    ligneDepart--; colonneDepart--; ligneArrivee--; colonneArrivee--;
    labyrinthe = malloc(sizeof(char)*hauteur*largeur);
    visites = malloc(sizeof(char)*hauteur*largeur);
    for(int i=0; i<hauteur*largeur; i++) {
        fscanf(fichierLab, " %hhd", &labyrinthe[i]);
        visites[i] = 0;
    }
    parcoursProfondeur(ligneDepart, colonneDepart, DEPART);
    free(labyrinthe);
    free(visites);
    return 0;
}