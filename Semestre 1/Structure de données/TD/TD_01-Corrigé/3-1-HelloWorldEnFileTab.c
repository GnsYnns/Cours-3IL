#include "fileTab.h"

#include<stdio.h>

int main() {
    char helloWorld[] = "Hello World! Bonjour tout le monde !";
    int i;

    // version caractères
    fileTab* fileCar = creerFile();
    i=0;
    while(helloWorld[i]!='\0') {
        enfiler(fileCar, &helloWorld[i]);
        i++;
    }

    char* recupCar = defiler(fileCar);
    while(recupCar != NULL) {
        printf("%c", *recupCar);
        recupCar = defiler(fileCar);
    }
    printf("\n");

    supprimerFile(fileCar);

    // version chaîne de caractères
    fileTab* fileChaine = creerFile();
    char nouveauMot = 1;
    i=0;
    while(helloWorld[i]!='\0') {
        if(nouveauMot) {
            enfiler(fileChaine, helloWorld+i);
        }
        nouveauMot = helloWorld[i]==' ';
        if(nouveauMot) {
            helloWorld[i]='\0';
        }
        i++;
    }
    
    char** recupChaine = defiler(fileChaine);
    while(recupChaine != NULL) {
        printf("%s ", recupChaine);
        recupChaine = defiler(fileChaine);
    }
    printf("\n");
    supprimerFile(fileChaine);

    return 0;
}