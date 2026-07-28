#include "4-5-tas.h"

void entasser(int tas[], int i, int val) {
    int tmp;
    int parent = (i - 1) / 2;
    tas[i] = val;
    while(i>0 && tas[i]>tas[parent]) {
        tmp = tas[i];
        tas[i] = tas[parent];
        tas[parent] = tmp;
        i = parent;
        parent = (i - 1) / 2;
    }
}

/* ne sert pas finalement...*/
int indicePlusGrandDesEnfants(int tas[], int i) {
    return tas[2*i+1]>tas[2*i+2]?2*i+1:2*i+2;
}

int deraciner(int tas[], int taille) {
    int racine = tas[0];
    tas[0] = tas[taille-1];
    int pos = 0;
    char echange=1;
    int eg, ed;
    do {
        if(pos*2+2<taille) { // 2 enfants
            eg = tas[2*pos+1];
            ed = tas[2*pos+2];
            if(eg>=ed && eg>tas[pos]) {
                tas[2*pos+1] = tas[pos];
                tas[pos] = eg;
                pos = 2*pos+1;
            } else if(ed>eg && ed>tas[pos]) {
                tas[2*pos+2] = tas[pos];
                tas[pos] = ed;
                pos = 2*pos+2;
            } else {
                echange = 0;
            }
        } else if(pos*2+1<taille) { // 1 enfant
            eg = tas[2*pos+1];
            if(eg>tas[pos]) {
                tas[2*pos+1] = tas[pos];
                tas[pos] = eg;
                pos = 2*pos+1;
            } else {
                echange = 0;
            }
        } else {
            echange = 0;
        }
    } while(echange);
    return racine;
}
#include<stdio.h>
void trier(int tab[], int taille) {
    for(int i=1; i<taille; i++) {
        entasser(tab, i, tab[i]);
    }
    for(int i=taille-1; i>0; i--) {
        int val = deraciner(tab, i+1);
        for(int j=0; j<10; j++) {
printf("%d ", tab[j]);
        }
        printf("\n\n");
        tab[i] = val;
    }
}