#include<stdio.h>
#include<unistd.h>
#include<sys/wait.h>

int main() {

    int n;
    printf("Nombre de processus ?\n");
    scanf("%hd", &n);
    int i;
    pid_t pidc;
    for(i=0;i<n;i++){
        pidc = fork();
    
        if(pidc == 0) {
            printf("Je suis le processus n°%d, enfant de processus n°%d\n", getpid(), getppid());
            _exit(0);
        }
    }
    printf("Je suis le processus parent n°%d\n", getpid());
    
}
