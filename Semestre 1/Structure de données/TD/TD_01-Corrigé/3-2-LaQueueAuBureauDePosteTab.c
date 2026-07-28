#include "fileTab.h"

#include<stdio.h>
#include<stdlib.h>
#include<time.h>

int main() {
    fileTab* fileGuichet = creerFile();
    srand(time(NULL));
    int personnes[100];
    int nbPersonnes = 0;
    for(int i=0; i<100; i++) {
        if(rand()%2) {
            personnes[nbPersonnes] = nbPersonnes+1;
            enfiler(fileGuichet, personnes+nbPersonnes);
            nbPersonnes++;
            printf(" -> La personne %d se met à la queue\n", nbPersonnes);
        } else {
            void* recup = defiler(fileGuichet);
            if(recup == NULL) {
                printf("Le guichetier prend un café en attendant des clients !\n");
            } else {
                int numPersonne = *(int *)recup;
                printf(" <- La personne %d a été servie\n", numPersonne);
            }
        }
    }

    supprimerFile(fileGuichet);
    return 0;
}