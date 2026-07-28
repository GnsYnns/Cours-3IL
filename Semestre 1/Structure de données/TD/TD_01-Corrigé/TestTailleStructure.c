#include<stdio.h>

typedef struct {
    short a;
    int b;
    short c;
} str1;

typedef struct {
    short a;
    short c;
    int b;
} str2;

typedef struct {
    short a;
    double c;
    int b;
} str3;

typedef struct {
    double c;
    int b;
    short a;
} str4;

int main() {
    printf("taille de str1 : %d octets\n", sizeof(str1));
    printf("taille de str2 : %d octets\n", sizeof(str2));
    printf("taille de str3 : %d octets\n", sizeof(str3));
    printf("taille de str4 : %d octets\n", sizeof(str4));
    return 0;
}