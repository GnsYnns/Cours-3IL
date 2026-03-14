# 🐧 Aide-Mémoire : Commandes Shell & Scripting Bash

## 1. Navigation et Manipulation de Fichiers (Bases)

* **Se repérer** : `pwd` affiche le chemin du répertoire courant.

* **Lister** : `ls` liste les fichiers. `ls -l` affiche les détails et `ls -a` affiche les fichiers cachés.

* **Se déplacer** : `cd <chemin>` pour changer de répertoire. `cd ..` remonte d'un dossier. `cd -` retourne au répertoire précédent.

* **Créer/Supprimer** : `mkdir <dossier>` crée un répertoire. `rm <fichier>` supprime un fichier, `rm -r <dossier>` supprime un dossier et son contenu. `rmdir <dossier>` supprime un dossier vide.


* **Copier/Déplacer** : `cp <source> <dest>` pour copier. `mv <source> <dest>` pour déplacer ou renommer.

* **Lire un fichier** : `cat <fichier>` affiche tout le contenu. `less <fichier>` affiche page par page.


## 2. Historique et Raccourcis Clavier

* **Historique** : `history` affiche les commandes passées. `!n` relance la commande n° *n*. `!-1` ou `!!` relance la dernière commande.


* **Recherche** : `Ctrl + R` permet de chercher une commande dans l'historique.


* **Contrôle** : `Ctrl + C` stoppe la commande en cours. `Ctrl + Z` suspend la commande.


* **Complétion** : La touche `Tab` complète automatiquement les chemins ou commandes.



## 3. Globbing & Caractères Spéciaux

Le shell remplace ces caractères avant l'exécution de la commande:

* `*` : Remplace n'importe quelle chaîne (même vide).


* `?` : Remplace exactement UN caractère.


* `[abc]` : Remplace un caractère parmi *a*, *b* ou *c*. `[a-z]` pour un intervalle. `[!abc]` ou `[^abc]` pour tout sauf *a*, *b* ou *c*.


* **Protection** : `\` protège un seul caractère. `'...'` protège tout (rien n'est interprété). `"..."` protège les caractères sauf `$`, `\` et ```.



## 4. Redirections et Tubes (Pipes)

Chaque processus a une entrée standard (stdin, 0), une sortie standard (stdout, 1) et une sortie d'erreur (stderr, 2).

* `>` : Redirige la sortie vers un fichier (écrase le contenu).


* `>>` : Redirige la sortie vers un fichier (ajoute à la fin).


* `2>` : Redirige uniquement les erreurs vers un fichier.


* `2>>` : Ajoute les erreurs à la fin d'un fichier.


* `&>` : Redirige à la fois la sortie standard et les erreurs dans un seul fichier.


* `<` : Lit l'entrée depuis un fichier.


* `|` (Pipe) : Envoie la sortie d'une commande (cmd1) comme entrée de la suivante (cmd2). Ex: `cmd1 | cmd2 | cmd3`.



## 5. Recherche et Filtres (Outils de Traitement)

* **find** : Cherche des fichiers dans une arborescence.


* Options : `-name "motif"` (nom), `-iname` (insensible à la casse), `-type f/d` (fichier ou dossier), `-size +100M` (taille).


* Actions : `-exec cmd {} \;` exécute une commande sur les fichiers trouvés.




* **grep** : Cherche un motif ou une expression régulière dans un fichier.


* Options : `-i` (ignore casse), `-n` (affiche ligne), `-v` (inverse la recherche), `-E` (regex étendues).


* Regex : `^` (début de ligne), `$` (fin de ligne), `.` (un caractère).




* **Filtres utiles** :
* `wc` : Compte les lignes (`-l`), mots (`-w`), ou caractères (`-c`).


* `sort` : Trie les lignes par ordre alphabétique ou numérique.


* `uniq` : Supprime les doublons consécutifs (souvent utilisé après `sort`).


* `cut` : Extrait des colonnes d'un fichier.





## 6. Gestion des Processus

* **Visualiser** : `ps` affiche les processus.


* **Arrière-plan** : Ajouter `&` à la fin d'une commande la lance en arrière-plan. `bg` relance une tâche suspendue en arrière-plan. `fg` la ramène au premier plan.


* **Signaux (kill)** : Envoie un signal à un processus via son PID ou numéro de job (`%job`).


* `SIGTERM` (15) : Demande de terminaison propre (défaut).


* `SIGKILL` (9) : Tuer de force (ne peut être intercepté).



## 7. Utilisateurs et Permissions

* **Utilisateurs/Groupes** : `useradd` crée un compte, `passwd` modifie le mot de passe. `id` ou `groups` affichent les informations de l'utilisateur.


* **Changer de propriétaire** : `chown <utilisateur>:<groupe> <fichier>`.


* **Permissions (chmod)** : S'applique à (u)ser, (g)roup, (o)thers.
* *Symbolique* : `chmod g+rx fichier` ajoute lecture/exécution au groupe.

* *Octale* : `chmod 755 fichier`. Les droits sont Lecture (r=4), Écriture (w=2), Exécution (x=1).


* **umask** : Masque par défaut soustrait aux droits maximaux (ex: umask 022).



## 8. Programmation Bash (Scripting)

### Bases et Variables

* Le script doit commencer par le Shebang : `#!/bin/bash`.


* **Variables** : Déclaration sans espaces : `a=3`. Utilisation : `$a` ou `${a}`.


* **Variables spéciales** :
* `$0` : Nom du script.


* `$1, $2...` : Arguments n°1, n°2....


* `$#` : Nombre total d'arguments passés.


* `$@` ou `$*` : Tous les arguments.


* `$?` : Code de retour de la dernière commande (0 = succès, >0 = erreur).


* `$RANDOM` : Génère un nombre aléatoire.




* **Substitutions** : `$(( expression ))` pour les calculs mathématiques. `$( commande )` pour utiliser le résultat d'une commande.



### Conditions et Tests `[ ]`

Syntaxe : `if [ condition ]; then ... elif [ condition ]; then ... else ... fi`.
| Test sur fichier | Test sur chaîne | Test Numérique | Opérateurs Logiques |
| :--- | :--- | :--- | :--- |
| `-f` : est un fichier  | `==` : identiques  | `-eq` : égal  | `-a` : ET (AND)  |
| `-d` : est un répertoire | `!=` : différents | `-ne` : différent  | `-o` : OU (OR)  |
| `-r` : lisible  | `-z` : chaîne vide  | `-lt` / `-le` : < / $\le$ | `!` : NON (NOT)  |
| `-w` : inscriptible | `-n` : non vide | `-gt` / `-ge` : > / $\ge$ | |
| `-x` : exécutable | | | |

*Astuces conditions sur une ligne :* `cmd1 && cmd2` (cmd2 s'exécute si cmd1 réussit) ou `cmd1 || cmd2` (cmd2 s'exécute si cmd1 échoue).

### Boucles

* **While** (Tant que) :
```bash
while [ condition ]; do
    # commandes
done

```

(Réf. cours )


* **For** (Pour chaque) :
```bash
for var in liste; do
    # commandes
done

```

(Réf. cours )



## 9. Astuces Spécifiques aux Annales (Snippets Prêts à l'Emploi)

* **Compter des occurrences dans un fichier** : `grep -c "erreur" fichier.log`.


* **Boucle d'attente (jusqu'à la création d'un fichier)**:


```bash
while [ ! -f rapport.log ]; do
    sleep 1
done
tail -n 5 rapport.log

```


* **Filtre complet CSV (Extraire, trier, dédoublonner une adresse email)** : `cut -d',' -f3 clients.csv | sort | uniq`.


* **Cacher les messages d'erreur** : Toujours ajouter `2> /dev/null` à la fin de commandes comme `find` pour masquer les "Permission denied".


* **Créer une archive Tar.gz** : `tar -czvf /media/dd/sauvegarde.tar.gz /home/$USER/`.

---

### 1. Les Expressions Régulières (Regex) avec `grep`

Les expressions régulières sont utilisées avec `grep` pour chercher des motifs complexes dans des fichiers. Attention, leur syntaxe est plus puissante et différente des simples caractères spéciaux (jokers/globbing) du Shell.

**Ancres et Caractères :**

* `.` : Un seul caractère (n'importe lequel).


* `^` : La chaîne vide au début de la ligne (commence par).


* `$` : La chaîne vide à la fin de la ligne (termine par).


* `[abc]` : Une classe de caractères (n'importe quel caractère entre les crochets).


* `[^abc]` : N'importe quel caractère **ne figurant pas** dans les crochets.


* `x|y` : Le caractère x OU le caractère y.



**Quantificateurs (souvent utilisés avec `grep -E`) :**

* `?` : 0 ou 1 fois.


* `*` : 0 ou plusieurs fois.


* `+` : 1 ou plusieurs fois.


* `{n}` : Exactement *n* fois.


* `{n,m}` : De *n* à *m* fois.



*Exemple pratique :* `grep -E "^[A-Z].*erreur$" log.txt` (Cherche les lignes commençant par une majuscule et se terminant par le mot "erreur").

---

### 2. La Structure `case` (Alternative élégante au `if/elif`)

La structure `case` est parfaite quand une variable peut prendre plusieurs valeurs précises. C'est exactement ce qui est demandé dans l'Exercice 7 de l'annale pour gérer les rôles (admin, user, guest).

**Syntaxe type et solution pour l'annale :**

```bash
role=$1
repertoire="/home/nom_utilisateur/accueil/"

case $role in
    "admin")
        # [cite_start]Personne d'autre ne peut faire quoi que ce soit [cite: 1071]
        chmod 700 $repertoire
        ;;
    "user")
        # [cite_start]Son groupe a les droits en lecture et exécution/exploration [cite: 1071]
        chmod 750 $repertoire
        ;;
    "guest")
        # [cite_start]Tout le monde a tous les droits [cite: 1071]
        chmod 777 $repertoire
        ;;
    *)
        # Le cas par défaut (si le rôle n'est pas reconnu)
        echo "Rôle inconnu."
        exit 1
        ;;
esac

```

*Note : N'oublie pas les `;;` à la fin de chaque bloc et le `esac` (case à l'envers) pour fermer la structure.*

---

### 3. L'outil `awk` (Extraction avancée de colonnes)

La commande `awk` est conseillée dans le TP6 pour le script `getinfo.sh` qui doit récupérer des informations depuis des commandes comme `free` ou `df`. Contrairement à `cut` qui a besoin d'un délimiteur strict (comme une virgule), `awk` gère naturellement les espaces multiples (très fréquent dans les sorties système).

**Utilisation de base :**

* `awk '{print $1}'` : Affiche la première colonne.
* `awk '{print $NF}'` : Affiche la dernière colonne (NF = Number of Fields).
* `awk '{print $1 " texte " $3}'` : Concatène la colonne 1, du texte, et la colonne 3.

**Exemple d'application (TP6 - Stockage disponible) :**
Si la commande `df -h /` te renvoie : `/dev/sda1  476G  86G  390G  19% /`
Tu peux extraire les variables ainsi :

```bash
# Récupère "390G" (4ème colonne) et "476G" (2ème colonne)
df -h / | tail -n 1 | awk '{print $4 " sur " $2}'

```