#include "4-5-tas.h"

#include<stdio.h>
#include<stdlib.h>
#include<time.h>

int main() {
    const int NB = 10;
    int tableau[NB];
    srand(time(NULL));
    for(int i=0; i<NB; i++) {
        int val = rand()%30+1;
        printf("ajout de %d\n", val);
        tableau[i] = val;
    }
    trier(tableau, NB);
    for(int i=0; i<NB; i++) {
        printf("%d ", tableau[i]);
    }
    printf("\n");
    return 0;
}