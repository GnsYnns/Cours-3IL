#include <stdio.h>
#include <stdlib.h>
#include <pthread.h>

#define NB_THREADS 8

typedef struct {
    long start;
    long end;
    long long partial_sum;
} ThreadData;

void* sum_of_squares(void* arg) {
    ThreadData* data = (ThreadData*)arg;
    long long sum = 0;

    for (long i = data->start; i <= data->end; ++i) {
        sum += (long long)i * (long long)i;
    }

    data->partial_sum = sum;
    return NULL;
}

int main(int argc, char* argv[]) {
    if (argc != 2) {
        fprintf(stderr, "Usage: %s N\n", argv[0]);
        return EXIT_FAILURE;
    }

    long N = atol(argv[1]);
    if (N <= 0) {
        fprintf(stderr, "N doit être > 0\n");
        return EXIT_FAILURE;
    }

    pthread_t threads[NB_THREADS];
    ThreadData tdata[NB_THREADS];

    long chunk = N / NB_THREADS;
    long restant = N % NB_THREADS;

    long courant = 1;

    // Découpage en 8 sous-intervalles
    for (int i = 0; i < NB_THREADS; ++i) {
        long taille = chunk + (i < restant ? 1 : 0); // répartir le reste
        tdata[i].start = courant;
        tdata[i].end   = courant + taille - 1;
        tdata[i].partial_sum = 0;
        courant = tdata[i].end + 1;

        if (tdata[i].start <= tdata[i].end) {
            pthread_create(&threads[i], NULL, sum_of_squares, &tdata[i]);
        } else {
            // Aucun travail pour ce thread (si N < NB_THREADS par ex.)
            threads[i] = 0;
        }
    }

    // Récupération des résultats
    long long total = 0;
    for (int i = 0; i < NB_THREADS; ++i) {
        if (threads[i] != 0) {
            pthread_join(threads[i], NULL);
            total += tdata[i].partial_sum;
        }
    }

    printf("Somme des carres de 1 a %ld = %lld\n", N, total);

    return EXIT_SUCCESS;
}
