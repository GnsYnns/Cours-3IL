#include<stdio.h>

int main() {
    char phrase[1024];
    printf("Entrez la phrase codée\n");
    scanf(" %[^\n]", phrase);
    for(int i=1; i<26; i++) {
        int j=0;
        while(phrase[j]!='\0') {
            if(phrase[j]=='z')
                phrase[j]='a';
            else if(phrase[j] >= 'a' && phrase[j] < 'z')
                phrase[j]++;
            j++;
       }
        printf("décalage de %i -> %s\n", i, phrase);
    }
    return 0;
}