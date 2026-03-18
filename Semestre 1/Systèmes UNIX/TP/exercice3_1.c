#include<stdio.h>
int main() {

    // Init var
    short annee;
    float somme;
    //Recuperation et traitement
    printf("Quelle somme souhaitez-vous placer ?\n");
    scanf(" %hf", &somme);
    printf("Pour quelle durée ? (en années)\n");
    scanf(" %hd", &annee);

    //Traitement 
    for(int i=0; i<annee; i++){
        printf("Vous aviez une somme de %.2f.", somme);
        somme += somme*0.03;
        printf("Maintenant votre somme est de %.2f \n", somme);
    }

    return 0;
}