#include <stdio.h>
#include <stdlib.h>
#include <signal.h>
#include <string.h>
#include <unistd.h>

const char *signaux[] = {"SIGHUP", "SIGINT", "SIGQUIT", "SIGILL", "SIGTRAP", "SIGABRT", "SIGBUS", "SIGFPE", "SIGKILL", "SIGUSR1", "SIGSEGV", "SIGUSR2", "SIGPIPE", "SIGALRM", "SIGTERM", "SIGSTKFLT", "SIGCHLD", "SIGCONT", "SIGSTOP", "SIGTSTP", "SIGTTIN", "SIGTTOU", "SIGURG", "SIGXCPU", "SIGXFSZ", "SIGVTALRM", "SIGPROF", "SIGWINCH", "SIGIO", "SIGPWR", "SIGSYS"};

void recuperationSignal(int signal) {
    printf("Réception d'un signal %s (numéro : %d)\n", signaux[signal-1], signal);
}

int main() {
    printf("Processus réceptionnant les signaux : %d\n", getpid());
    struct sigaction act;
    act.sa_handler = recuperationSignal;
    sigemptyset(&act.sa_mask);
    act.sa_flags = 0;
    for (int i = 1; i < 32; ++i) {
        sigaction(i, &act, NULL);
    }
    while (1) {
        sleep(1);
    }
    return 0;
}