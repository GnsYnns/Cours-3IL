#include<stdio.h>
int main() {
    short nombre;
    printf("Entrez un nombre\n");
    scanf("%hd", &nombre);

    printf("%hd vaux en base hexadécimale %x\n", nombre, nombre);

    return 0;
}
