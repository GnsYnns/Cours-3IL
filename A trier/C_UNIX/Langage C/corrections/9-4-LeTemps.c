#include<stdio.h>
#include<stdlib.h>

typedef struct {
    char jours;
    char heures;
    char minutes;
} STemps;

STemps* nbMin2STemps(int nbM) {
    STemps* temps = malloc(sizeof(STemps));
    temps->jours = nbM / 1440; // 60 * 24 = 1440
    nbM %= 1440;
    temps->heures = nbM / 60;
    temps->minutes = nbM % 60;
    return temps;
}

int STemps2nbMin(STemps* temps) {
    return temps->minutes + temps->heures * 60 + temps->jours * 1440;
}

int main() {
    char rep;
    do {
        printf("1 - convertir un nombre de minutes en jours hh:mm\n");
        printf("2 - convertir jours hh:mm en un nombre de minutes\n");
        printf("3 - quitter\n");
        scanf(" %hhd", &rep);
        switch(rep) {
            case 1 :
                printf("Saisir le nombre de minutes\n");
                int nbM;
                scanf(" %d", &nbM);
                STemps* resultat = nbMin2STemps(nbM);
                printf("Correspond à %hhdj %02hhd:%02hhd\n", resultat->jours, resultat->heures, resultat->minutes);
                free(resultat);
                break;
            case 2 :
                printf("Saisir le temps sous la forme #j ##:##\n");
                STemps temps;
                scanf(" %hhd j %hhd : %hhd", &(temps.jours), &(temps.heures), &(temps.minutes));
                printf("Correspond à %d minutes\n", STemps2nbMin(&temps));
                break;
            case 3 :
                break;
            default :
                fprintf(stderr, "choix incorrect\n");
                break;
        }
    } while(rep != 3);
}