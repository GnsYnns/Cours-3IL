#include "4-5-tas.h"

#include<stdio.h>
#include<stdlib.h>
#include<time.h>

int main() {
    const int NB = 10;
    int tas[NB];
    srand(time(NULL));
    for(int i=0; i<NB; i++) {
        int val = rand()%30+1;
        printf("ajout de %d\n", val);
        entasser(tas, i, val);
    }
    for(int j=NB-1; j>=0; j--) {
        printf("VAL j=%d\n", j);
    int coupure = 1;
    for(int i=0; i<=j; i++) {
        if(coupure==i) {
            printf("\n");
            coupure = 1+i*2;
        }
        printf("%d ", tas[i]);
    }
    printf("\n");
    printf("déracinements successifs :\n");
        printf("%d\n", deraciner(tas, j+1));
    }
    return 0;
}