#include<stdio.h>
#include<stdlib.h>
#include<string.h>
#include<time.h>
#include <ctype.h>

void melanger(char *debut, char *fin){
    int len = fin - debut +1;
    if(len <= 3)return;
    int i;
    for(i=0; i<50; i++){
        int a = rand() % (len - 2)+1;
        int b = rand() % (len - 2)+1; 
        char tmp = debut[a];
        debut[a] = debut[b];
        debut[b] = tmp;
    }
}

int main() {
    char phrase[501];
    printf("Entrez une phrase\n");
    fgets(phrase,501,stdin);

    srand(time(NULL));

    int i =0;
    while (phrase[i]!= '\0')
    {
        if(isalpha((unsigned char)phrase[i])){
            int debut = i;
            while (isalpha((unsigned char)phrase[i]))
            {
                i++;
            }
            int fin = i-1;
            melanger(&phrase[debut], &phrase[fin]);
        }
        else{
            i++;
        }
    }
    printf("Version mélangée :\n%s \n", phrase);
    return 0;
}