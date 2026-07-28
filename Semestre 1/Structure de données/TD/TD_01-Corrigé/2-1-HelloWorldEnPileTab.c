#include "pileTab.h"
#include<string.h>
#include<stdio.h>

int main() {
    char helloWorld[] = "Hello World! Bonjour tout le monde !";
    int i;

    // version caractères
    pileTab* pileCar = creerPile();
    for(i=strlen(helloWorld)-1; i>=0; i--) {
        empiler(pileCar, &helloWorld[i]);
    }

    char* recupCar = depiler(pileCar);
    while (recupCar != NULL) {
        printf("%c", *recupCar);
        recupCar = depiler(pileCar);
    }
    printf("\n");
    
    supprimerPile(pileCar);

    // version chaînes de caractères
    pileTab* pileChaine = creerPile();
    for(i=strlen(helloWorld)-1; i>=0; i--) {
        if(helloWorld[i]==' ') {
            helloWorld[i]='\0';
            empiler(pileChaine, helloWorld+i+1);
        }
    }
    empiler(pileChaine, helloWorld);

    char** recupChaine = depiler(pileChaine);
    while(recupChaine != NULL) {
        printf("%s ", recupChaine);
        recupChaine = depiler(pileChaine);
    }
    printf("\n");
    supprimerPile(pileChaine);

    return 0;
}