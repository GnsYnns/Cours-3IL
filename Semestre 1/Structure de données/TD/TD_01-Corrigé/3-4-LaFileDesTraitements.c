#include<stdio.h>
#include<pthread.h>
#include<unistd.h>
#include<stdlib.h>

#include "file.h"

void* test(void* d) {
    int* pVal = (int*)d;
    printf("début %d\n", *pVal);
    sleep(1);
    *pVal*=2;
    printf("fini\n");
}

file* traitements;
pthread_mutex_t mutex_file;

typedef struct {
    void* (*fonction)(void*);
    void* parametre;
} travail;

travail* recupererTravail() {
    pthread_mutex_lock(&mutex_file);
    travail* t = defiler(traitements);
    pthread_mutex_unlock(&mutex_file);
    return t;
}

void* travailleur(void* donnees) {
    travail* t = recupererTravail();
    while(t != NULL) {
        t->fonction(t->parametre);
        free(t);
        t = recupererTravail();
    }
}

int main() {
    const int NB_THREADS = 7;
    const int NB_TRAITEMENTS = 30;
    pthread_t ids[NB_THREADS];
    int resultats[NB_TRAITEMENTS];
    pthread_mutex_init(&mutex_file, NULL);
    traitements = creerFile();
    for(int i=0; i<NB_TRAITEMENTS; i++) {
        resultats[i] = i+1;
        travail* t = malloc(sizeof(travail));
        t->fonction = &test;
        t->parametre = &resultats[i];
        enfiler(traitements, t);
    }
    for(int i=0; i<NB_THREADS; i++) {
        enfiler(traitements, NULL);
    }
    for(int i=0; i<NB_THREADS; i++) {
        if(pthread_create(&(ids[i]), NULL, travailleur, NULL)) {
            printf("le thread n'a pu être créé...\n");
            return 1;
        }
    }
    for(int i=0; i<NB_THREADS; i++) {
        pthread_join(ids[i], NULL);
    }
    supprimerFile(traitements);
    return 0;
}