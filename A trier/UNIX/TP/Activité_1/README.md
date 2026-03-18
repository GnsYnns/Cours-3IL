# R1.04  TP 1


- Récupérez l'archive [`tp1.tgz`](tp1.tgz) et décompactez la obligatoirement dans votre répertoire personnel.

[[_TOC_]]

## Shell

Le système d'exploitation est un logiciel qui joue deux rôles principaux :
1. servir d'intermédiaire entre les programmes et les éléments matériels de l'ordinateur,
2. gérer le partage des différentes ressources.
  
C'est le premier programme exécuté au démarrage de la machine, et c'est le seul qui reste en permanence en exécution.

Cette partie fondamentale du système est appelée **noyau** (*kernel*).

Le noyau s'occupe de la gestion de la mémoire, de l'accès à la CPU, des accès aux périphériques.
Il masque l'hétérogénéité du matériel, en fournissant un accès normalisé à celui-ci sous forme de services.

Les utilisateurs et les programmeurs peuvent demander l'accès à ces services par des **appels systèmes**. Un appel système est fait soit directement (en langage C par exemple), soit indirectement en utilisant une **commande** réalisant un tel appel.

Un interpréteur de commandes est un logiciel système faisant partie des composants de base d'un système d'exploitation. Appelé *shell* (coquille autour du noyau), sa fonction est d'interpréter les commandes qu'un utilisateur tape au clavier.

Sous unix, le shell a toujours été le moyen privilégié d'interaction avec le système. Il est apparu dès la première version d'unix (*Thompson shell*). Depuis, il en existe de nombreuses variantes, dont l'une des plus populaire est le bash (*Bourne Again SHell*, basé sur sh ou *bourne SHell* d'où son nom).

![historiqueUnix.svg](historiqueUnix.svg "Historique")

Le *shell* est un interpréteur de commandes. Les commandes sont saisies sur un terminal. Celui-ci affiche d'ordinaire une **invite de commande** ou *prompt*. Celle-ci est souvent composée d'informations de contexte et finit généralement par un caractère indiquant le statut de l'utilisateur : `$` (pour un utilisateur ordinaire) ou `#` pour l'administrateur du système (super-utilisateur nommé *root*).

![](prompt.svg "*Prompt*")

Les commandes saisies prennent la forme de plusieurs mots séparés par des espaces (leur nombre importe peu).
Le premier mot est la commande elle-même. Les autres sont les **arguments**. Parmi ces arguments, certains sont des **options** de la commande. Ces options sont de la forme `-o` (forme courte avec `o` désignant l'option) ou `--option` (forme longue).

![](cmd.svg "Commande")

Exemple :
```
$ date -u
mer. 20 oct. 2021 08:41:11 UTC
$ date --universal
mer. 20 oct. 2021 08:41:19 UTC
```

Les commandes sont de deux types :
1. commande interne ; directement exécutée par bash
2. commande externe ; programme différent de bash

Il est possible de connaitre le status (externe ou interne) d'une commande en utilisant la commande `type`.


Les commandes sont accompagnées d'une documentation. Cette documentation revêt principalement trois formes :
1. aide interne à la commande : il suffit de commettre une erreur dans la commande ou d'utiliser une option : `-h` ou `--help`,
2. commande `man` (*MANual*) pour une aide plus structurée : nom/synopsis/description/... Le man est découpé en section. Les commandes figurent dans la section `(1)` du manuel,
3. commande `help` pour une description des commandes **internes** au bash,


Le man utilise `less` pour afficher une page de manuel . Cet utilitaire comporte quelques commandes internes pour faciliter la navigation et la recherche :
- les touches `↑` , `↓`, `⇞` et `⇟`  permettent de se déplacer dans la page
- `h` pour obtenir l'aide
- `/` recherche un motif (`n` suivant, `N` précédent)
- `&` n'affiche **que** les lignes contenant le motif
- ...


### Questions

- Exécutez la commande `cd -pasbon`. Vous devriez obtenir l'aide interne de `cd`, 
- Consultez l'aide interne de `date` avec `--help`. Qu'est-ce-que `Epoch` ?
- Consultez la page de man de `date`. Trouvez comment afficher la date du jour sur le modèle suivant : `25 décembre 2024` (indication : pensez à mettre le format entre `""`).
- Consultez l'aide de la commande interne `type`.


## Système de fichiers


![arbo.svg](arbo.svg "Arborescence")

Les fichiers et les dossiers (ou répertoires) sont organisés sous unix selon une arborescence : la racine (`/`) est un dossier qui contient tout le reste, les nœuds sont les autres dossiers (qui contiennent d'autres dossiers ou des fichiers), les feuilles sont des fichiers ou des dossiers (vides). La figure montre un exemple d'organisation de dossiers et de fichiers.

Cette organisation des fichiers et des dossiers ressemble à ce qui existe sous Windows. La principale différence est qu'ici tous les  éléments (même ceux situés sur une clé usb par exemple) sont organisés au sein d'une unique arborescence (on ne retrouve pas les `C:`, `D:`, etc de Windows).

Un chemin d'accès ou *path* est une expression pour désigner une ressource (fichier ou répertoire) dans l'arborescence. Il est constitué d'une liste de noms identifiant les branches du chemin séparés par des `/`.

On distingue deux types de chemins :
- chemin **absolu** qui commence par `/` (ou `~`, raccourci qui désigne de manière **absolue** le répertoire de travail d'un utilisateur). Exemple : `/usr/local/bin/npm` ou `/home/E24007JB/Images/Im1.jpg`
- chemin **relatif** qui **ne commence pas** par `/` et part du répertoire courant. On peut utiliser les symboles suivants : `..` répertoire parent,  `.` répertoire courant. Exemple : `../iut/un.c` ou `Im1.jpg`


Commandes de base de navigation et de modification du système de fichiers :

- `pwd` (*Print Working Directory*) affiche le chemin absolu du répertoire courant
- `cd` (*Change Directory*) change le répertoire courant
- `ls` (*LiSt directory contents*) liste le contenu du répertoire courant
- `mkdir` *MaKe DIRectories* crée un répertoire
- `rmdir` *ReMove DIRectories* supprime un répertoire (obligatoirement vide)
- `rm`  (*ReMove*)  supprime un objet du système de fichier (fichier ou répertoire)
- `touch` crée un fichier vide (ou met à jour l'horodatage du fichier).
- `mv` (*Move*) déplace (ou renomme) un objet du système de fichier (fichier ou répertoire)
- `cp` (*CoPy*)  copie un objet du système de fichier (fichier ou répertoire)


### Questions
- Consultez les pages de manuel des différentes commandes données.
- Exécutez la commande `cd` sans argument. Quel est votre répertoire courant ?
- Exécutez la commande `cd Tp1` pour changer de répertoire courant.
- À l'aide de la commande `pwd`, vérifiez que le répertoire courant est `/home/vous/Tp1` (ou `/var/home/vous/Tp1` particularité locale).
- À l'aide de la commande `ls`, listez le contenu du répertoire courant (qui doit être `/home/vous/Tp1`).
- Exécutez la commande `cd` sans argument.
Parmi les commandes suivantes, laquelle ne vous donne pas le contenu de votre répertoire personnel ?
```
$ ls vous
$ ls ~
$ ls ~vous
$ ls /home/vous
```
- Positionnez le répertoire courant dans le répertoire `/home/vous/Tp1`.
- Créez un répertoire `Trav`.
- Sans vous déplacer, créez un répertoire `Un` dans le répertoire `Trav`.
- Positionnez le répertoire courant dans le nouveau répertoire (`Un`).
- Créez le fichier (vide) `unTexte.txt` dans le répertoire courant.
- À partir du répertoire courant `/home/vous/Tp1/Trav/Un`, on souhaite ajouter un répertoire `Deux` dans le répertoire `Trav`. Quelle commande ne va pas fonctionner ?
```
$ mkdir ../Deux
$ mkdir Deux
$ mkdir ~/Tp1/Trav/Deux
$ mkdir /home/vous/Tp1/Trav/Deux
```
- Depuis le répertoire `/home/vous/Tp1/Trav/Deux`, copiez le fichier `unTexte.txt` dans le répertoire `Deux`.
- Changez le nom du fichier `unTexte.txt` en `leTexte.txt` dans le répertoire `Un`.
- En relatif, positionnez vous dans le répertoire `~/Tp1/Trav`. 
- Supprimez le répertoire `Deux` ainsi que le fichier qu'il contient.
- On souhaite créer l'arborescence suivante :
	```
    A/
    └── A
        └── A
            └── B
                └── B
                    └── A
    ```

	Comment procédez vous ? 


## Utilisateur et droits

Les système unix sont des systèmes multi-utilisateurs. Un utilisateur est donc identifié et se voit attribuer des droits. Il existe deux types d'utilisateurs :
1. le super-utilisateur nommé `root`, qui peut créer des utilisateur, accorder des droits, ...
2. les autres,


Les utilisateurs possèdent un `login`, un identifiant `uid` (*User Id*), un groupe principal `gid` et éventuellement des groupes secondaires.


À l'aide de la commande `id`, retrouvez votre `uid`, votre `gid` et votre répertoire personnel. Appartenez-vous à des groupes secondaires ?

À un objet du système de fichier sont associés des droits. Ces droits s'appliquent à trois publics différents : 
1. le propriétaire, 
2. les membres de son groupe
3. les autres. 

Pour chacun de ces public est associé un triplet de permission. Pour un fichier, le premier caractère indique l'autorisation (`r`) ou l'interdiction de lecture (`-`), le second  l'autorisation (`w`) ou l'interdiction d'écriture (`-`) et le troisième l'autorisation (`x`) ou l'interdiction d'exécution (`-`). Pour un répertoire, le premier caractère indique le listage, le second la modification du contenu de ce répertoire et le troisième le positionnement (par `cd`) dans ce répertoire.


![](droits.svg "Droit")


`chmod` permet au propriétaire d'un objet du système de fichier d'en modifier les droits. `chmod` peut s'utiliser de deux manières différentes :

1. symbolique : sous la forme `chmod qui op droits` où :
	- `qui` : `u` *user*, `g` *group*, `o` *other* les autre, `a` *all* tous
	- `op` : `+` ajoute, `-` supprime, `=` positionne/remplace
	- `droits` : une combinaison de `rwx`
	Exemple :
```
$ ls -l fichier.txt
-rw-r--r-- 1 remm-jf iut 16 15 oct.  10:50 fichier.txt
$ chmod u+x,g=wx,o-r fichier.txt
$ ls -l fichier.txt
-rwx-wx--- 1 remm-jf iut 16 15 oct.  10:50 fichier.txt
```
2. numérique : 3 fois la combinaison des droits en considérant que r=4, w=2, x=1. Par exemple rx=4+1=5. Illustration :
```
$ ls -l fichier.txt
-rw-r--r-- 1 remm-jf iut 16 15 oct.  10:50 fichier.txt
$ chmod 750 fichier.txt
$ ls -l fichier.txt
-rwxr-x--- 1 remm-jf iut 16 15 oct.  10:50 fichier.txt
```

Deux commandes `chown` et `chgrp` permettent de changer le propriétaire ou le groupe du propriétaire d'un fichier. Elles ne sont accessible que par `root`, sauf `chgrp` utilisable pour le propriétaire d'un fichier, s'il s'agit d'en modifier le groupe pour un groupe auquel il appartient également.

### Question
- Consultez les pages de manuel de `chmod`, `chown` et `chgrp`
- Positionnez vous dans le répertoire `Tp1/Trois`. Créez un répertoire `Dossier`. Quels sont les droits de ce dossier ?
- Changez de manière symbolique les droits du fichier `illisible.txt` de manière à ce que tout le monde puisse le visualiser. Vérifiez, en le visualisant (à l'aide d'un éditeur de texte).
- Changez de manière symbolique les droits du fichier `cmd.sh`de manière à ce que vous puissiez l'exécuter. Vérifiez, en l'exécutant (`./cmd.sh`)
- Changez de manière symbolique les droits du répertoire  `Impenetrable` de manière à ce que vous puissiez y accéder. Vérifiez, en vous y positionnant.
- Changez de manière numérique les droits du fichier `illisible2.txt` de manière à ce que tout le monde puisse le visualiser. Vérifiez, en le visualisant (à l'aide d'un éditeur de texte).
- Changez de manière numérique les droits du fichier `cmd2.sh` de manière à ce que vous puissiez l'exécuter. Vérifiez, en l'exécutant.
- Changez de manière numérique les droits du répertoire  `Impenetrable2` de manière à ce que vous puissiez y accéder. Vérifiez, en vous y positionnant.
- Le répertoire `PourTous` doit permettre à tous les étudiants d'info mais pas aux gea d'y placer un fichier. Comment vous y prenez-vous ?

## Fichiers texte

Un fichier ordinaire est une série d'octets enregistrés sur un support de stockage et identifié par un chemin dans l'arborescence. Quand un fichier ne contient que des caractères imprimables, il est qualifié de **fichier texte**, par opposition à **fichier binaire**. Sa manipulation est alors très facile depuis le shell.

Commandes utiles :
- consultation de tout ou partie du fichier :
`cat` concaténer des fichiers et les afficher sur la sortie standard, `tail` afficher la dernière partie de fichiers et `head` afficher le début de fichiers   
- navigation : `more` et `less` qui permettent de paginer l'affichage et de rechercher des motifs. `less` (à préférer à `more`, bien plus limité) est l'outil utilisé par le `man` (voir plus haut pour les commandes).
- édition : `nano`, `vi(m)`, `emacs`, ...


Des fichiers csv ont été placés dans le répertoire `Quatre`.

### Questions

- Visualisez le fichier `personnes10.csv` à l'aide de la commande `cat`
- À l'aide de la commande `cat`, affichez le fichier `personne.csv`, en numérotant les lignes.
- Visualisez les 2 premières lignes du fichier `personnes10.csv` à l'aide de la commande `head`.
- Visualisez les 2 dernières lignes du fichier `personnes10.csv` à l'aide de la commande `tail`.
- Visualisez les dernières lignes (toutes à l’exception de la première) du fichier `personnes10.csv` à aide de la commande `tail`.
- À l'aide de `less` et de `&` trouver le nombre d'occurrences de `Gabrielle` dans le fichier `personne.csv`.


## Archivage et compression de données

### Compression
La compression d'un fichier permet de réduire l'espace occupé par celui-ci. Il existe des compressions avec ou sans perte (i.e. il est possible ou pas de retrouver les données initiales). Seuls les algorithmes de compression sans pertes sont utilisés sur des fichiers "informatiques". La commande `gzip` (*Gnu ZIP*) est la commande standard qui permet de compresser un fichier sur un système unix (donc linux).

### Questions
- Copiez `/etc/mime.types` dans votre répertoire courant puis compressez le
- Recopiez à nouveau `/etc/mime.types` dans votre répertoire courant
- Comparez les tailles respectives des deux fichiers
- Cette fois à la main décompressez `tp1.tgz`. Vous devriez obtenir un fichier `tp1.tar` de 51200 octets.
- Utilisez `zcat` pour visualiser le fichier `mime.types.gz`


### Archivage
Archiver consiste à regrouper une arborescence de fichiers et de répertoires dans un seul fichier, sans forcement le compresser. La commande permettant de créer des archives est la commande `tar`. Cette commande est bien sûr souvent utilisé en conjonction avec la commande `gzip` vue précédemment. Les principales options dont dispose `tar` sont les suivantes : 
- une action : `-c` création `-x` extraction `-t` test
- `-f` le fichier source ou destination de l'archive
- `-v` verbeux pour obtenir une sortie de la commande plus explicite


### Questions
- Consultez (brièvement) la page de man de `tar`
- Désarchivez le fichier `tp1.tar` obtenu à la section précédente.
- Placez-vous dans le répertoire `Tp1` et créez une archive non compressé `quatre.tar` contenant le répertoire `Quatre` (indiqué relativement).
- Testez votre archive précédente. Vous devriez obtenir le résultat suivant :  
	```
	drwxr-xr-x  0 iut     iut         0 25 oct  2021 Quatre/
	-rwxr-x---  0 iut     iut      1793 25 oct  2021 Quatre/personnes.csv
	-rwxr-x---  0 iut     iut       183 25 oct  2021 Quatre/personnes10.csv
	```
- Créez un répertoire `Destination1` et extrayez votre archive dans ce répertoire en vous y plaçant
- Créez un répertoire `Destination2` et extrayez votre archive dans ce répertoire sans vous y placer, par l'option adéquate
- Créez maintenant une archive contenant le répertoire `Quatre`compressée par `gzip` en utilisant la bonne option de `tar`
- Vous souhaitez maintenant ne lister que le contenu du répertoire `Trois` dans l'archive `tp1.tgz` du début
- Compressez `tp1.tar` et comparez (par exemple à l'aide de la commande `diff`) ce fichier au fichier `tp1.tgz`
- Créez une archive contenant le répertoire `Quatre`compressée par `bzip2` en utilisant la bonne option de `tar`. Comparez la taille obtenue à celle obtenue avec une compression à l'aide de `gzip`.


## Pour aller plus loin

- Utilisez `vimtutor`.
- Copiez le ficher `personnes.csv` dans `personnes101.csv`. À l'aide de `vim`, ajouter M. Jean Martin entre les lignes 19 et 20. Sauvegardez et quittez.
- À l'aide de `vim`, remplacez les occurrences de `Mlle` par `Mme` (vous avez du croiser la commande de substitution `:s%` dans `vimtutor`...). Sauvegardez sous `personneMme.csv` et quittez.
