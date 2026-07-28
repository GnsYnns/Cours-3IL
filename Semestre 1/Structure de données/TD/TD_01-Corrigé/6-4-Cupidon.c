#include <stdio.h>
#include <stdlib.h>
#include <time.h>

void methode1(int*, int, int);
void methode2(int*, int, int);
void methode3(int*, int, int);

int main() {
    const int NB_VAL = 2000;
    const int SOMME = 2587;
    int valeurs[NB_VAL];
    time_t s = time(NULL);
    printf("rand : %d\n", s);
    srand(s);
    valeurs[0]=rand()%100;
    for(int i=1; i<NB_VAL; i++) {
        valeurs[i]= valeurs[i-1] + rand()%100;
        if(valeurs[i-1]>valeurs[i]) {
            printf("ERREUR\n");
        }
    }
    methode1(valeurs, NB_VAL, SOMME);
    methode2(valeurs, NB_VAL, SOMME);
    methode3(valeurs, NB_VAL, SOMME);
    return 0;
}

void methode1(int* tab, int taille, int somme) {
    int i=0, j=taille-1;
    while(i<j && tab[i]+tab[j]!=somme) {
        //printf("%d\t", tab[i]+tab[j]);
        if(tab[i]+tab[j]>somme) {
            j--; //printf("j--\n");
        } else {
            i++; //printf("i++\n");
        }
    }
    if(i<j) {
        printf("Oui, il y a deux valeurs dans le tableau dont la somme est celle souhaitée :\n%d + %d = %d\n", tab[i], tab[j], somme);
    } else {
        printf("Non, il n'y a pas deux valeurs dans le tableau dont la somme est celle souhaitée\n");
    }
}

void methode2(int* tab, int taille, int somme) {
    int i=0, j=1;
    while(i<taille-1 && tab[i]+tab[j]!=somme) {
        j++;
        if(j==taille) {
            i++;
            j = i+1;
        }
    }
    if(j<taille) {
        printf("Oui, il y a deux valeurs dans le tableau dont la somme est celle souhaitée :\n%d + %d = %d\n", tab[i], tab[j], somme);
    } else {
        printf("Non, il n'y a pas deux valeurs dans le tableau dont la somme est celle souhaitée\n");
    }
}

void methode3(int* tab, int taille, int somme) {
    int i=-1, j;
    do {
        i++;
        int min=1, max=taille-1;
        j=(max-min)/2+min;
        while(min<max && tab[i]+tab[j]!=somme) {
            if(tab[i]+tab[j]>somme) {
                max = j-1;
            } else {
                min = j+1;
            }
            j=(max-min)/2+min;
        }
    } while(i<taille-1 && tab[i]+tab[j]!=somme);
    if(i<taille-1) {
        printf("Oui, il y a deux valeurs dans le tableau dont la somme est celle souhaitée :\n%d + %d = %d\n", tab[i], tab[j], somme);
    } else {
        printf("Non, il n'y a pas deux valeurs dans le tableau dont la somme est celle souhaitée\n");
    }
}
