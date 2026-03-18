#include <stdio.h>
#include <sys/mman.h>
#include <fcntl.h>
#include <unistd.h>
int main() {

    const char* CHEMIN = "/memoirePartagee";
    const size_t TAILLE = sizeof(int);
    int mem = shm_open(CHEMIN, O_RDONLY, 0666);

    if(mem==-1) {perror("shm_open : "); return 1; }

    int* tabParatage = mmap(NULL, TAILLE, PROT_READ, MAP_SHARED, mem, 0);

    if(tabParatage == MAP_FAILED) { perror("mmap : "); return 3; }

    while (1) {
        printf("%d\n", tabParatage[0]);
        fflush(stdout);                 // forcer l'affichage
        sleep(5);                       // optionnel, juste pour ne pas spammer
    }

    munmap(tabParatage, TAILLE);
    close(mem);
    return 0;
}