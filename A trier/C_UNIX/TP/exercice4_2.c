#include<stdio.h>
int main() {

    int beuzeu = 7;
    int i = 0;
    do {
        printf("%d\n", i);
        i++;
    }
    while (i%beuzeu==0 || i%10==7 || i/10==7 || i<100);
    printf("Beuzeu\n");
    return 0;
}