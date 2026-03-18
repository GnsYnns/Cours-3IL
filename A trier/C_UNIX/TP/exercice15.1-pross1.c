#include<stdio.h>
#include<sys/mman.h>
#include<fcntl.h>
#include<unistd.h>
#include<time.h>
#include<stdlib.h>

int main(void) {
    const char* CHEMIN = "/memoirePartagee";
    const size_t TAILLE = sizeof(int);

    // Ouvrir / créer la mémoire partagée (une seule fois)
    int mem = shm_open(CHEMIN, O_CREAT | O_RDWR, 0666);
    if (mem == -1) {
        perror("shm_open");
        return 1;
    }

    // Redimensionner l'objet de mémoire partagée
    if (ftruncate(mem, TAILLE) == -1) {
        perror("ftruncate");
        close(mem);
        return 2;
    }

    // Mapper la mémoire (une seule fois)
    int* tabPartage = mmap(NULL, TAILLE, PROT_READ | PROT_WRITE, MAP_SHARED, mem, 0);
    if (tabPartage == MAP_FAILED) {
        perror("mmap");
        close(mem);
        return 3;
    }

    // Initialise rand() (tu avais déjà <time.h> et <stdlib.h>)
    srand((unsigned)time(NULL));

    while (1) {
        tabPartage[0] = rand() % 101; 
        printf("%d\n", tabPartage[0]);
        fflush(stdout);                 
        sleep(1);                       
    }

    munmap(tabPartage, TAILLE);
    close(mem);
    return 0;
}
