# 📝 Fiche de Révision : Structures de Données

## 1. Listes Chaînées

Chaîne où chaque maillon possède une donnée et pointe vers le suivant.

* **Avantages :** Taille dynamique (pas de taille fixe), ne nécessite pas de zone mémoire continue.


* **Inconvénients :** Pas d'accès direct à une donnée (il faut tout parcourir).


* **Variantes (TD) :**
* *Doublement chaînée :* Contient un pointeur vers le maillon `suivant` ET le `precedent` (parcours bidirectionnel).


* *Circulaire :* Le pointeur `suivant` du dernier élément pointe vers le premier élément de la liste.




* **Cas limites (Points d'attention lors de la suppression) :** Toujours vérifier si la liste est vide, si on supprime le premier, le dernier, ou l'unique élément. Ne pas oublier de libérer la mémoire (`free`).



## 2. Piles (Stacks)

Structure de données fonctionnant selon le principe **LIFO** (Last In First Out : le dernier entré est le premier sorti).

* **Opérations de base :** Empiler (Push) et Dépiler (Pop).


* **Implémentations possibles :**
* *Liste chaînée :* Empiler = Ajouter en tête ; Dépiler = Retirer le 1er élément.


* *Tableau :* Utilise un entier `sommet` (initialisé à -1) et une `capacite`. Si tableau plein, utiliser `realloc` pour l'agrandir.




* **Cas d'usage :** Analyse syntaxique (ex: vérifier les parenthèses) , algorithme des Tours de Hanoï.



## 3. Files (Queues)

Structure de données fonctionnant selon le principe **FIFO** (First In First Out : le premier entré est le premier sorti).

* **Opérations de base :** Enfiler (Enqueue) et Défiler (Dequeue).


* **Implémentations possibles :**
* *Liste chaînée :* On garde un pointeur `tete` (pour défiler) et `queue` (pour enfiler).


* *Tableau circulaire :* On avance la `tete` et la `queue` avec un modulo la capacité : `(queue + 1) % capacite` pour éviter de déborder du tableau.




* **Cas d'usage :** File d'attente classique , évaluation d'expressions arithmétiques via l'algorithme "Shunting-yard" (Notation polonaise inverse).



## 4. Arbres

Structure hiérarchique composée de nœuds (racine en haut, feuilles en bas) structurés par niveaux/profondeur.

* **Arbre Binaire :** Chaque nœud a au maximum 2 enfants (gauche et droit).


* **Arbre Binaire de Recherche (ABR) :** Pour tout nœud, $enfant\_gauche < parent \leq enfant\_droit$.


* **Types d'arbres binaires :**
* *Parfait :* Tous les niveaux sont complets.


* *Presque complet :* Tous les niveaux sont pleins sauf le dernier, qui est tassé à gauche.


* **Le Tas (Heap) :** Arbre binaire presque complet où la valeur du parent est $\geq$ à ses enfants.

* S'implémente très bien dans un **tableau continu** (nœuds rangés niveau par niveau). Utile pour l'algorithme de Tri par tas.




* **Cas d'usage :** Code de Huffman (compression de données en créant un arbre basé sur l'occurrence des lettres).



## 5. Graphes

Structure non hiérarchique contenant des nœuds reliés par des chemins.

* **Lexique :**
* *Orienté* = arcs (flèches).


* *Non orienté* = arêtes. La notion de voisins et de "degré" (nombre de voisins) s'applique.


* *Pondéré* = Valeurs/poids sur les arêtes.




* **Représentations en mémoire :** Liste de nœuds, Liste de sommets + Liste d'arêtes, ou Matrice d'adjacence.


* **Parcours :**
* *Profondeur (DFS) :* On va de voisin en voisin non visité jusqu'au bout, puis on remonte (utilise la récursivité/pile). Utile pour résoudre des labyrinthes.


* *Largeur (BFS) :* On visite tous les voisins directs, puis les voisins de ces voisins (utilise une file d'attente).




* **Plus court chemin :** Algorithme de Dijkstra.



## 6. Complexité Algorithmique

Mesure l'efficacité en temps d'exécution (et espace) estimée selon la taille $N$ des données, notée $C(algo)$.

* **Règles d'or :** Ne compter que l'opération la plus coûteuse (dominante), ignorer les constantes (Notation de Landau $O()$).


* **Ordres de grandeur (Du plus rapide au plus lent) :**
1. $O(1)$ : Constante 


2. $O(\log_2(N))$ : Logarithmique 


3. $O(N)$ : Linéaire 


4. $O(N \log_2(N))$ : Linéarithmique ou quasi-linéaire 


5. $O(N^2)$ : Quadratique 


6. $O(N^3)$ : Cubique 


7. $O(N^\alpha)$ : Polynomiale 


8. $O(e^N)$ : Exponentielle 


9. $O(N!)$ : Factorielle 

---

## 3. Structures de Données en Langage C (Copier-Coller)

### La Liste Simplement Chaînée

```c
typedef struct maillon {
    void* pDonnee;
    struct maillon* suivant;
} maillonUnidirectionnel;

typedef struct {
    maillonUnidirectionnel* premier;
} listeSimplementChainee; 

```

### La Pile (Stack)

**Version Liste Chaînée :**

```c
typedef struct {
    maillonUnidirectionnel* haut;
} pile;

```

**Version Tableau :**

```c
typedef struct {
    int capacite;
    void** pDonnees;
    int sommet;
} pileTab; 
```

### La File (Queue)

**Version Liste Chaînée :**

```c
typedef struct {
    maillonUnidirectionnel* queue;
    maillonUnidirectionnel* tete;
} file;

```

**Version Tableau :**

```c
typedef struct {
    void** pDonnees;
    int capacite;
    int tete;
    int queue;
} fileTab;

```

### L'Arbre Binaire

```c
typedef struct arbreB {
    void* pDonnee;
    struct arbreB* eGauche;
    struct arbreB* eDroit;
} arbreBinaire;
```

### Le Graphe (Pondéré, via Liste de Nœuds/Adjacence)

```c
typedef struct maillon {
    int destination;
    int distance;
    struct maillon* suivant;
} maillonSommet;

typedef struct {
    int nbSommets;
    maillonSommet** voisins;
} graphe;

```

---

## 2. La Mesure de la Complexité Algorithmique

La complexité $C(algo)$ évalue l'efficacité en temps d'exécution selon la taille des données, indépendamment de la machine .

### Méthode de Calcul (L'exemple de la somme)

Prenons l'exemple du calcul de la somme d'un tableau de taille `N` (notée `taille` dans l'algorithme) :

1. **Dénombrement exact des opérations :**
* Boucle `Pour i = 1 à taille - 1` : S'exécute $taille - 1$ fois .


* Nombre d'affectations de réels : $taille + 1$ fois.


* Nombre d'additions de réels : $taille - 1$ fois.


* Nombre d'affectations et additions d'entiers (compteur de boucle) : $taille + 1$ et $taille - 1$ fois .


* Comparaisons d'entiers : $taille - 1$ fois.




2. **Règle d'or : Que compter ?**
* On ne garde que l'opération la plus coûteuse ou le terme dominant. Ici, $C(somme) = taille - 1$.




3. **Ordre de grandeur (Notation de Landau $O()$) :**
* L'ordre de grandeur est plus important que la valeur exacte.


* 
**Simplifications :** Supprimer les coefficients multiplicateurs, supprimer les ajouts/soustractions de constantes (le `-1`), et supprimer les termes non dominants .


* 
**Résultat :** Pour cet algorithme, l'ordre de grandeur est la taille du tableau, donc $O(N)$.


### Simplifications Rapides (Exemples)

* Si le calcul exact donne $C(N) = N - 1$, la complexité est $O(N)$.


* Si le calcul exact donne $C(N) = 2 \times N - 3$, la complexité est $O(N)$.


* Si le calcul exact donne $C(N) = N^2 + N - 5$, le terme dominant est $N^2$, la complexité est $O(N^2)$.