#include<stdio.h>

int main(int argc, char* argv[]) {
    if(argc != 2) {
        fprintf(stderr, "usage : %s fichier_de_valeur\n", argv[0]);
        return 1;
    }
    FILE* fichier = fopen(argv[1], "r");
    if(fichier == NULL) {
        fprintf(stderr, "Le fichier n'a pu être ouvert\n");
        return 2;
    }
    int max=0;
    int valP, val, suite=1, vinq=0;    
    fscanf(fichier, " %d", &valP);
    while(fscanf(fichier, " %d", &val)!=EOF) {
        if(valP == val) {
            suite++;
        } else {
            if(suite>max) {
                max = suite;
                vinq = valP;
            }
            suite = 1;
            valP = val;
        }
    }
    fclose(fichier);
    printf("Valeur apparaissant le plus de fois de suite : %d\n", vinq);
    return 0;
}