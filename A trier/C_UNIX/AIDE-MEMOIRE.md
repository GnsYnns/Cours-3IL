# AIDE-MÉMOIRE LANGAGE C - ÉVALUATION

## 📌 BASES DU LANGAGE C

### Types de données
```c
char c = 'A';           // 1 octet, caractère
short s = 100;          // 2 octets, entier court
int i = 1000;           // 4 octets, entier
long l = 100000L;       // 8 octets, entier long
float f = 3.14F;        // 4 octets, réel simple précision
double d = 3.14159;     // 8 octets, réel double précision
unsigned int u = 50;    // Toujours positif
```

### Formatage printf/scanf
```c
%d ou %i    // int
%hd         // short
%ld         // long
%u          // unsigned int
%f          // float/double
%.2f        // 2 chiffres après virgule
%c          // char
%s          // chaîne de caractères
%p          // pointeur (adresse)
%x          // hexadécimal
%%          // afficher %
```

### Opérateurs
```c
// Arithmétiques: +  -  *  /  %
// Comparaison: ==  !=  <  >  <=  >=
// Logiques: &&  ||  !
// Binaires: &  |  ^  ~  <<  >>
// Ternaire: condition ? valeur_si_vrai : valeur_si_faux
// Incrémentation: ++  --
```

---

## 🔄 STRUCTURES DE CONTRÔLE

### Conditionnelles
```c
if (condition) {
    // code
} else if (autre_condition) {
    // code
} else {
    // code
}

switch (variable) {
    case valeur1:
        // code
        break;
    case valeur2:
        // code
        break;
    default:
        // code
}
```

### Boucles
```c
// For classique
for (int i = 0; i < n; i++) {
    // code
}

// While
while (condition) {
    // code
}

// Do-while (exécuté au moins 1 fois)
do {
    // code
} while (condition);
```

---

## 📊 TABLEAUX ET CHAÎNES

### Tableaux
```c
// Déclaration et initialisation
int tab[5] = {1, 2, 3, 4, 5};
int tab2[3];  // Non initialisé

// Accès
tab[0] = 10;
int valeur = tab[2];

// Tableau 2D
int matrice[3][4];  // 3 lignes, 4 colonnes
matrice[1][2] = 5;
```

### Chaînes de caractères
```c
char chaine[50] = "Bonjour";
char str[] = "Auto-dimensionné";

// Fonctions utiles (string.h)
strlen(str);              // Longueur
strcpy(dest, src);        // Copie
strcat(dest, src);        // Concaténation
strcmp(str1, str2);       // Comparaison (0 si égal)
```

### Manipulation caractères
```c
// Test de caractères (ctype.h)
isdigit(c);   // Est un chiffre ?
isalpha(c);   // Est une lettre ?
islower(c);   // Est minuscule ?
isupper(c);   // Est majuscule ?
tolower(c);   // Convertir en minuscule
toupper(c);   // Convertir en majuscule
```

---

## 🏗️ STRUCTURES

### Définition et utilisation
```c
// Définition
struct Point {
    int x;
    int y;
};

// Déclaration
struct Point p1;
struct Point p2 = {10, 20};

// Accès aux champs
p1.x = 5;
p1.y = 10;

// Avec typedef (sans mot-clé struct)
typedef struct {
    char nom[50];
    int age;
} Personne;

Personne p;
p.age = 25;
```

### Énumérations
```c
enum Jour {LUNDI, MARDI, MERCREDI};  // LUNDI=0, MARDI=1...
enum Couleur {ROUGE=1, VERT=2, BLEU=4};
```

---

## 👉 POINTEURS

### Bases
```c
int x = 10;
int *ptr = &x;        // ptr contient l'adresse de x
int valeur = *ptr;    // Déréférencement: valeur = 10
*ptr = 20;            // Modifie x à travers le pointeur

// Adresse et valeur
&x      // Adresse de x
*ptr    // Valeur pointée par ptr
```

### Pointeurs et tableaux
```c
int tab[5] = {1, 2, 3, 4, 5};
int *p = tab;         // tab est un pointeur vers tab[0]

// Équivalences
tab[i]  ==  *(tab + i)
&tab[i] ==  tab + i

// Parcours avec pointeur
for (int *p = tab; p < tab + 5; p++) {
    printf("%d ", *p);
}
```

### Pointeurs et structures
```c
struct Point p;
struct Point *ptr = &p;

// Accès aux champs
(*ptr).x = 5;    // Avec déréférencement
ptr->x = 5;      // Notation simplifiée (équivalent)
```

---

## 🔧 FONCTIONS

### Déclaration et définition
```c
// Prototype (dans .h)
int somme(int a, int b);

// Définition (dans .c)
int somme(int a, int b) {
    return a + b;
}

// Appel
int resultat = somme(5, 3);
```

### Passage de paramètres
```c
// Par valeur (copie)
void fonction(int x) {
    x = 10;  // Ne modifie pas l'original
}

// Par référence (pointeur)
void modifier(int *x) {
    *x = 10;  // Modifie l'original
}

int val = 5;
modifier(&val);  // val devient 10
```

### Tableaux en paramètres
```c
// Tableau 1D
void afficher(int tab[], int taille) {
    for (int i = 0; i < taille; i++) {
        printf("%d ", tab[i]);
    }
}

// Tableau 2D
void afficher2D(int mat[][4], int lignes) {
    // Le nombre de colonnes doit être spécifié
}
```

---

## 💾 ALLOCATION DYNAMIQUE

### Fonctions principales (stdlib.h)
```c
// Allocation
int *ptr = malloc(n * sizeof(int));
if (ptr == NULL) {
    // Erreur d'allocation
}

// Réallocation (redimensionnement)
ptr = realloc(ptr, nouvelle_taille * sizeof(int));

// Libération
free(ptr);
ptr = NULL;  // Bonne pratique

// Allocation initialisée à 0
int *ptr = calloc(n, sizeof(int));
```

---

## 📁 FICHIERS (E/S DE HAUT NIVEAU)

### Flux standards (stdio.h)
```c
// Ouverture
FILE *f = fopen("fichier.txt", "r");  // Lecture
FILE *f = fopen("fichier.txt", "w");  // Écriture (écrase)
FILE *f = fopen("fichier.txt", "a");  // Ajout (append)
FILE *f = fopen("fichier.txt", "r+"); // Lecture/Écriture

if (f == NULL) {
    perror("fopen");
    return 1;
}

// Lecture
char c = fgetc(f);              // Un caractère
char buffer[100];
fgets(buffer, 100, f);          // Une ligne
fscanf(f, "%d %s", &x, str);    // Formaté

// Écriture
fputc('A', f);                  // Un caractère
fputs("texte\n", f);            // Une chaîne
fprintf(f, "%d %s", x, str);    // Formaté

// Fermeture
fclose(f);
```

---

## 🔨 FICHIERS (E/S DE BAS NIVEAU)

### Appels système (fcntl.h, unistd.h)
```c
// Ouverture
int fd = open("fichier.txt", O_RDONLY);        // Lecture seule
int fd = open("fichier.txt", O_WRONLY);        // Écriture seule
int fd = open("fichier.txt", O_RDWR);          // Lecture/Écriture
int fd = open("fichier.txt", O_WRONLY|O_CREAT|O_TRUNC, 0644);

if (fd == -1) {
    perror("open");
    return errno;
}

// Lecture/Écriture
char buffer[1024];
ssize_t n = read(fd, buffer, sizeof(buffer));
write(fd, "texte", 5);

// Fermeture
close(fd);
```

### Permissions (sys/stat.h)
```c
S_IRUSR   // Lecture propriétaire
S_IWUSR   // Écriture propriétaire
S_IXUSR   // Exécution propriétaire
S_IRGRP   // Lecture groupe
S_IWGRP   // Écriture groupe
S_IROTH   // Lecture autres
S_IWOTH   // Écriture autres

// Exemple
int fd = open("file.txt", O_CREAT|O_WRONLY, S_IRUSR|S_IWUSR);
```

---

## 🔀 PROCESSUS

### fork() - Création de processus
```c
#include <unistd.h>
#include <sys/wait.h>

pid_t p = fork();

switch (p) {
    case -1:
        // Erreur
        perror("fork");
        break;

    case 0:
        // Code du processus FILS
        printf("Je suis le fils, PID=%d\n", getpid());
        break;

    default:
        // Code du processus PÈRE
        printf("Je suis le père, PID=%d, fils=%d\n", getpid(), p);
        wait(NULL);  // Attendre la fin du fils
        break;
}
```

### exec() - Remplacement de processus
```c
// Remplace le processus actuel par une nouvelle commande
execlp("ls", "ls", "-la", NULL);  // Si succès, ne retourne jamais
perror("execlp");  // Seulement en cas d'erreur

// Variantes
execl("/bin/ls", "ls", "-la", NULL);
execvp("ls", argv);
```

### wait() - Synchronisation
```c
int status;
pid_t pid = wait(&status);        // Attend n'importe quel fils
pid_t pid = waitpid(p, &status, 0);  // Attend un fils spécifique

// Vérification du statut
if (WIFEXITED(status)) {
    int code = WEXITSTATUS(status);
}
```

---

## 📡 SIGNAUX

### Gestion des signaux (signal.h)
```c
#include <signal.h>

// Définir un gestionnaire
void gestionnaire(int sig) {
    printf("Signal %d reçu\n", sig);
}

// Méthode moderne (sigaction)
struct sigaction act;
act.sa_handler = gestionnaire;
sigemptyset(&act.sa_mask);
act.sa_flags = 0;
sigaction(SIGINT, &act, NULL);  // Ctrl+C

// Signaux courants
SIGINT     // Interruption (Ctrl+C)
SIGTERM    // Terminaison
SIGKILL    // Tuer (ne peut pas être intercepté)
SIGTSTP    // Stop (Ctrl+Z)
SIGUSR1/2  // Signaux utilisateur
SIGALRM    // Alarme (timer)
```

---

## 🔗 MÉMOIRE PARTAGÉE (IPC)

### POSIX Shared Memory
```c
#include <sys/mman.h>
#include <fcntl.h>

// Création/Ouverture
int shm = shm_open("/nom", O_CREAT|O_RDWR, 0666);
if (shm == -1) {
    perror("shm_open");
}

// Définir la taille
ftruncate(shm, sizeof(int) * 10);

// Mapper en mémoire
int *ptr = mmap(NULL, sizeof(int) * 10,
                PROT_READ|PROT_WRITE, MAP_SHARED, shm, 0);
if (ptr == MAP_FAILED) {
    perror("mmap");
}

// Utilisation
ptr[0] = 42;

// Nettoyage
munmap(ptr, sizeof(int) * 10);
close(shm);
shm_unlink("/nom");  // Supprimer (uniquement processus principal)
```

---

## 🚦 SÉMAPHORES

### POSIX Semaphores
```c
#include <semaphore.h>

// Création/Ouverture
sem_t *sem = sem_open("/nom", O_CREAT, 0666, 1);  // 1 = valeur initiale
if (sem == SEM_FAILED) {
    perror("sem_open");
}

// Opérations
sem_wait(sem);    // P() - Décrémenter (bloquant si 0)
sem_post(sem);    // V() - Incrémenter
sem_trywait(sem); // Tentative non bloquante

// Nettoyage
sem_close(sem);
sem_unlink("/nom");  // Supprimer
```

### Pattern mutex (exclusion mutuelle)
```c
sem_t *mutex = sem_open("/mutex", O_CREAT, 0666, 1);

sem_wait(mutex);
// SECTION CRITIQUE
sem_post(mutex);
```

### Pattern synchronisation
```c
// Sémaphore pour synchroniser père et fils
sem_t *sem_fils = sem_open("/fils", O_CREAT, 0666, 1);  // Ouvert
sem_t *sem_pere = sem_open("/pere", O_CREAT, 0666, 0);  // Fermé

// Fils
sem_wait(sem_fils);
printf("Fils : étape %d\n", i);
sem_post(sem_pere);

// Père
sem_wait(sem_pere);
printf("Père : étape %d\n", i);
sem_post(sem_fils);
```

---

## 🧵 THREADS (POSIX)

### Création et synchronisation
```c
#include <pthread.h>

// Fonction du thread
void* fonction_thread(void* arg) {
    int *val = (int*)arg;
    printf("Thread: %d\n", *val);
    return NULL;
}

// Création
pthread_t thread;
int donnee = 42;
pthread_create(&thread, NULL, fonction_thread, &donnee);

// Attendre la fin
pthread_join(thread, NULL);
```

---

## ⚠️ GESTION D'ERREURS

### Vérification et messages
```c
#include <errno.h>

// Afficher l'erreur
if (erreur) {
    perror("nom_fonction");  // Affiche "nom_fonction: message d'erreur"
    return errno;            // Code d'erreur
}

// Codes de retour typiques
return 0;      // Succès
return 1;      // Erreur générale
return errno;  // Code d'erreur système
```

---

## 🎯 ASTUCES POUR L'ÉVALUATION

### Compilation
```bash
# Basique
gcc -o programme fichier.c

# Avec warnings
gcc -Wall -Wextra -o programme fichier.c

# Multi-fichiers
gcc -o programme main.c fonctions.c

# Avec bibliothèques système
gcc -o programme fichier.c -lrt -lpthread
```

### Débuggage rapide
```c
// Afficher une variable
printf("DEBUG: x=%d\n", x);

// Afficher un pointeur
printf("DEBUG: ptr=%p, *ptr=%d\n", (void*)ptr, *ptr);

// Point d'arrêt visuel
printf(">>> ICI <<<\n");
```

### Pièges courants
```c
// ❌ Oubli du &
scanf("%d", x);      // FAUX
scanf("%d", &x);     // CORRECT

// ❌ Comparaison avec =
if (x = 5)           // FAUX (affectation)
if (x == 5)          // CORRECT (comparaison)

// ❌ Débordement de tableau
int tab[5];
tab[5] = 10;         // FAUX (indices 0 à 4)
tab[4] = 10;         // CORRECT

// ❌ Oubli du \0 dans les chaînes
char s[5] = "hello"; // FAUX (besoin de 6 pour \0)
char s[6] = "hello"; // CORRECT

// ❌ Free sans malloc
int x;
free(&x);            // FAUX
int *p = malloc(sizeof(int));
free(p);             // CORRECT
```

---

## 📋 CHECKLIST RAPIDE

### Avant de rendre un programme
- [ ] Compilation sans warnings (`-Wall -Wextra`)
- [ ] Vérification des valeurs de retour (malloc, open, fork...)
- [ ] Gestion des erreurs avec perror()
- [ ] Fermeture des fichiers/descripteurs
- [ ] Libération de la mémoire (free)
- [ ] Nettoyage IPC (shm_unlink, sem_unlink)
- [ ] Tests avec cas limites (0, valeurs négatives, NULL)
