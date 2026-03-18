#include<stdio.h>
#include<stdlib.h>

int main(int argc, char *argv[]){

    FILE *f = fopen(argv[1], "r+");
    if (f == NULL) {
        perror("fopen");
        return 1;
    }

    int c;
    while((c = fgetc(f)) != EOF){
        if (c>= 'a' && c <= 'z')
        {
            if(c == 'z') c='a';
            else c+=1;
        }
        fseek(f, -1L, SEEK_CUR);
        fputc(c, f);
    }
    fclose(f);

}

