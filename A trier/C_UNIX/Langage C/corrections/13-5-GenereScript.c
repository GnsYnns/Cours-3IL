#include<stdio.h>
#include<fcntl.h>
#include<sys/stat.h>
#include<unistd.h>
#include<string.h>
#include<errno.h>

int main() {
    const char QUITTER = 'q';
    int fd = open("script", O_WRONLY|O_CREAT|O_TRUNC, S_IRUSR|S_IWUSR|S_IXUSR);
    if(fd == -1) {
        perror("open");
        return 1;
    }
    write(fd, "#!/bin/bash\n", 12);
    char buffer[256];
    printf("Entrer une commande\n");
    scanf(" %[^\n]", buffer);
    while(buffer[0]!=QUITTER || buffer[1]!='\0') {
        write(fd, buffer, strlen(buffer));
        write(fd, "\n", 1);
        printf("Entrer une commande ou %c pour terminer\n", QUITTER);
        scanf(" %[^\n]", buffer);
    }
    close(fd);
    execl("./script", NULL);
}