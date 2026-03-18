#include<stdio.h>

int main() {
    int a, b;
    printf("Suite de la forme u_n = a x n + b\n");
    printf("a = ");
    scanf(" %d", &a);
    printf("b = ");
    scanf(" %d", &b);
    for(int n=0; n<20; n++) {
        printf("u%d = %d\n", n, a*n+b);
    }
    return 0;
}