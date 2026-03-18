---

# VERSION 1 : FICHE ULTRA-COMPACTE (A4 RECTO-VERSO)

## RECTO : STATISTIQUES DESCRIPTIVES & PROBABILITÉS GÉNÉRALES

### 1. STATISTIQUE DESCRIPTIVE (UNIVARIÉE)
**Types de variables** :
* **Qualitatif** : Nominal (couleur), Ordinal (classement).
* **Quantitatif** : Discret (dénombrable, ex: nb enfants), Continu (intervalle, classes).

**Regroupement en Classes (Variables Continues)**
* **Règle de Sturges** (nb de classes $k$) : $k \approx 1 + 3.322 \log_{10}(n)$.
* **Amplitude** $a_i = e_{sup} - e_{inf}$.
* **Densité de fréquence** (pour histogramme à pas variable) : $d_i = \frac{n_i}{a_i}$ (l'aire est proportionnelle à l'effectif).

**Paramètres de Position**
* **Moyenne** ($\bar{x}$) :
    * Discret : $\bar{x} = \frac{1}{n} \sum n_i x_i$
    * Classé : $\bar{x} = \frac{1}{n} \sum n_i c_i$ (où $c_i$ est le **centre** de classe).
    * Propriété : $\bar{y} = a\bar{x} + b$ si $y = ax+b$.
* **Médiane** ($Me$) : Valeur qui coupe l'échantillon en 2 parts égales ($F(Me) = 0.5$).
    * *Discret* : Si $n$ impair $\to x_{(n+1)/2}$. Si $n$ pair $\to \frac{x_{n/2} + x_{n/2+1}}{2}$.
    * *Classé* (**Interpolation Linéaire**) : Repérer la classe médiane $[L_{inf}, L_{sup}[$ où $F_i$ dépasse 0.5.
        $$Me = L_{inf} + \left( \frac{0.5 - F_{inf}}{F_{sup} - F_{inf}} \right) \times a_i$$
* **Quartiles** : $Q_1$ ($25\%$), $Q_3$ ($75\%$). Même méthode d'interpolation que la médiane en remplaçant $0.5$ par $0.25$ ou $0.75$.

**Paramètres de Dispersion**
* **Variance** ($V(X)$ ou $\sigma^2$) : Moyenne des carrés des écarts.
    * Formule théorique : $\frac{1}{n} \sum n_i (x_i - \bar{x})^2$.
    * **Théorème de König-Huygens (CALCUL RAPIDE)** :
        $$V(X) = \overline{x^2} - (\bar{x})^2 = \left( \frac{1}{n}\sum n_i x_i^2 \right) - (\bar{x})^2$$
* **Écart-type** : $\sigma_X = \sqrt{V(X)}$. (Même unité que $X$).
* **Coefficient de Variation** : $CV = \frac{\sigma}{\bar{x}}$ (comparaison de dispersion indépendante de l'échelle).
* **Écart Interquartile (EIQ)** : $Q_3 - Q_1$.
* **Boîte à Moustaches (Tukey)** :
    * Boîte de $Q_1$ à $Q_3$. Trait à $Me$.
    * Moustaches : Jusqu'au min/max dans la limite de $1.5 \times EIQ$. Au-delà = **Valeurs aberrantes**.

**Règle de Tchebytcheff** (Vue en Annales)
Pour toute distribution (forme inconnue) : La proportion de données dans $[\bar{x} - k\sigma ; \bar{x} + k\sigma]$ est au moins $1 - \frac{1}{k^2}$ (pour $k > 1$).

---

### 2. PROBABILITÉS : BASES & COMBINATOIRE

**Analyse Combinatoire**

- **Permutations** (Ordre, sans répétition, tout l'ensemble) : $P_n = n!$
  - _Avec répétition_ (mot MISSISSIPPI) : $\frac{n!}{n_1! n_2! \dots}$
- **Arrangements** (Ordre, sans remise, sous-ensemble $k$) : $A_n^k = \frac{n!}{(n-k)!}$
- **Combinaisons** (Pas d'ordre, sans remise, sous-ensemble $k$) : $C_n^k = \binom{n}{k} = \frac{n!}{k!(n-k)!}$

**Axiomes et Formules**

- $P(A \cup B) = P(A) + P(B) - P(A \cap B)$.
- Si $A$ et $B$ **incompatibles** (disjoints) : $P(A \cap B) = 0 \Rightarrow P(A \cup B) = P(A) + P(B)$.
- **Probabilité Conditionnelle** :
  $$P(A|B) = \frac{P(A \cap B)}{P(B)}$$
- **Indépendance** : $A$ indép. de $B \iff P(A \cap B) = P(A) \times P(B) \iff P(A|B) = P(A)$.

**Théorèmes Fondamentaux (CAS CLASSIQUES EXAMEN)**

- **Probabilités Totales** (Si $C_1...C_n$ partition de $\Omega$) :
  $$P(A) = \sum P(A \cap C_i) = \sum P(A|C_i)P(C_i)$$
- **Théorème de Bayes** (Inversion du conditionnement) :
  $$P(C_k|A) = \frac{P(A|C_k)P(C_k)}{P(A)} = \frac{P(A|C_k)P(C_k)}{\sum P(A|C_i)P(C_i)}$$
  _Astuce : Utilisé souvent pour les exercices type "Diagnostic médical" ou "Défaut pièce usine"._

---

## VERSO : LOIS DE PROBABILITÉ & MÉTHODOLOGIES D'EXAMEN

### 3. VARIABLES ALÉATOIRES DISCRÈTES (V.A.D.)

**Généralités**

- Loi de probabilité : Couples $(x_i, p_i)$ avec $\sum p_i = 1$.
- **Espérance** : $E(X) = \sum x_i p_i$. (C'est la moyenne théorique).
- **Variance** : $V(X) = E(X^2) - [E(X)]^2 = \sum x_i^2 p_i - [E(X)]^2$.

**Lois Usuelles (À PAR CŒUR)**

| Loi           | Notation               | Définition / Usage                                      | $P(X=k)$                            | $E(X)$    | $V(X)$    |
| :------------ | :--------------------- | :------------------------------------------------------ | :---------------------------------- | :-------- | :-------- |
| **Bernoulli** | $\mathcal{B}(p)$       | 1 épreuve, succès/échec                                 | $p^k(1-p)^{1-k}$                    | $p$       | $p(1-p)$  |
| **Binomiale** | $\mathcal{B}(n, p)$    | $n$ épreuves de Bernoulli indép. Nb de succès.          | $\binom{n}{k} p^k (1-p)^{n-k}$      | $np$      | $np(1-p)$ |
| **Poisson**   | $\mathcal{P}(\lambda)$ | Événements rares dans un intervalle temps/espace donné. | $\frac{e^{-\lambda} \lambda^k}{k!}$ | $\lambda$ | $\lambda$ |

**Approximation** : $\mathcal{B}(n, p) \approx \mathcal{P}(\lambda = np)$ si $n \ge 30$, $p \le 0.1$ et $np < 15$.

---

### 4. VARIABLES ALÉATOIRES CONTINUES (BASES)

- Définies par une densité $f(x)$. $P(a \le X \le b) = \int_a^b f(x)dx$.
- $P(X=a) = 0$ pour tout $a$.

**Loi Normale** $\mathcal{N}(\mu, \sigma)$

- Centrage et réduction : Si $X \sim \mathcal{N}(\mu, \sigma)$, alors $Z = \frac{X - \mu}{\sigma} \sim \mathcal{N}(0, 1)$.
- Lecture table : $P(X \le a) = P(Z \le \frac{a-\mu}{\sigma}) = \Pi(z)$.
- Symétrie : $\Pi(-z) = 1 - \Pi(z)$.

---

### 5. MÉTHODOLOGIES RÉSOLUTION PROBLÈMES (ANNALES)

**MÉTHODE 1 : Calculs sur Données Groupées (Ex: Tableau "Notes")**

1.  **Identifier** : Classes $[e_{i}, e_{i+1}[$ et effectifs $n_i$.
2.  **Préparer** : Ajouter colonnes $c_i$ (centres), $n_i c_i$ (pour moyenne), $N_i$ (Cumulés croiss.).
3.  **Médiane** : Trouver $N_i \ge n/2$. Appliquer formule interpolation.
    - _Piège_ : Ne pas confondre effectifs $n_i$ et cumulés $N_i$.

**MÉTHODE 2 : Probabilités "Fondations" / "Usines" (Bayes)**

- _Contexte_ : On a des causes ($C_1, C_2$) et un effet commun ($A$). On connait $P(A|C_1)$.
- **Question** : "Sachant qu'il y a défaut ($A$), probabilité que ce soit la cause 1 ($C_1$) ?"

1.  **Arbre** : Dessiner l'arbre pondéré.
2.  **Total** : Calculer $P(A)$ avec probas totales (somme des branches qui finissent en A).
3.  **Inversion** : $P(C_1|A) = \frac{P(A \cap C_1)}{P(A)}$.

**MÉTHODE 3 : Transmission de Données / Pièces défectueuses (Binomiale)**

- _Contexte_ : On répète $n$ fois une action (bits envoyés, voitures garées). Succès proba $p$.
- **Question 1** : "Proba d'avoir exactement $k$ erreurs" $\to$ Formule directe $\binom{n}{k} p^k (1-p)^{n-k}$.
- **Question 2** : "Au moins 1 erreur" $\to$ Passer par l'événement contraire : $1 - P(X=0)$.
- **Question 3** : "Probabilité conditionnelle sur V.A." (ex: $P(X=0 | X \text{ pair})$).
  - Définition : $\frac{P(X=0 \cap X \text{ pair})}{P(X \text{ pair})}$. Or $X=0$ est pair, donc numérateur $= P(X=0)$.
  - Dénominateur : $P(X=0) + P(X=2) + \dots$

**MÉTHODE 4 : Parking / Dimensionnement (Binomiale vs Poisson)**

- Si on cherche une probabilité de saturation (ex: $k > 4$ voitures pour 4 places).
- Calculer $P(X > 4) = 1 - P(X \le 4) = 1 - [P(0)+P(1)+P(2)+P(3)+P(4)]$.

**MÉTHODE 5 : Tchebytcheff (Inégalité)**

- Données : Moyenne $\bar{x}$, écart-type $\sigma$.
- Intervalle demandé : $[\bar{x} - \Delta ; \bar{x} + \Delta]$.
- Trouver $k$ : $\Delta = k\sigma \implies k = \Delta / \sigma$.
- Conclusion : Proportion $\ge 1 - 1/k^2$.

### 6. ASTUCES & PIÈGES

- **Vocabulaire** :
  - "Au moins 1" $\to$ Penser à $1 - P(0)$.
  - "Au plus 2" $\to$ $P(0) + P(1) + P(2)$.
- **Formules** :
  - $\binom{n}{0} = 1$, $\binom{n}{1} = n$, $\binom{n}{n} = 1$.
  - $0! = 1$.
  - $e \approx 2.718$.
- **Classes** : Pour la densité d'un histogramme, si les largeurs de classes doublent, diviser l'effectif par 2 pour la hauteur du rectangle.
- **Indépendance** : Ne jamais supposer l'indépendance sans la prouver ou l'avoir dans l'énoncé.

---

---

# VERSION 2 : COURS CONDENSÉ & DÉTAILLÉ

_(Support de révision pour comprendre la logique avant l'examen)_

## I. STATISTIQUE DESCRIPTIVE

### A. Le Traitement des Données Groupées (Classes)

En examen, on ne vous donne pas la liste brute des notes, mais un tableau : $[30-40[ : 5 \text{ étudiants}$.

1.  **Hypothèse fondamentale** : Répartition uniforme des individus dans la classe.
2.  **Le Centre de classe ($c_i$)** : Pour calculer la moyenne, on fait comme si tous les individus étaient au milieu. $c_i = \frac{borne_{inf} + borne_{sup}}{2}$.
3.  **L'Interpolation Linéaire (Médiane/Quartiles)** :
    - C'est une règle de trois. On cherche $x$ tel que $F(x) = \alpha$ (ex: 0.5 pour la médiane).
    - On se place dans la classe concernée. On suppose que la fréquence cumulée augmente linéairement du début à la fin de la classe.
    - _Formule logique_ : $Me = \text{DébutClasse} + \text{Amplitude} \times \frac{\text{Chemin parcouru en fréquence}}{\text{Fréquence totale de la classe}}$.

### B. Variance et Écart-Type : Pourquoi König-Huygens ?

- Calculer $\sum (x_i - \bar{x})^2$ est long et propage les erreurs d'arrondi de la moyenne.
- Utiliser systématiquement **König-Huygens** : $V(X) = \overline{x^2} - (\bar{x})^2$.
  - Calculer la moyenne des carrés (colonne $n_i x_i^2$).
  - Calculer le carré de la moyenne.
  - Soustraire.

## II. PROBABILITÉS : LOGIQUE ET MÉTHODES

### A. Les Arbres de Probabilité (Bayes)

Les exercices type "Fondations" (Annales) suivent toujours ce schéma :

1.  **Niveau 1** : Les causes (ex: Tassement de sol $B$, Pas de tassement $\bar{B}$).
2.  **Niveau 2** : Les conséquences conditionnelles (ex: Instabilité $A$ sachant $B$).
3.  **Question classique** : "On observe une instabilité ($A$), quelle est la probabilité qu'il y ait eu un tassement ($B$) ?" -> On cherche $P(B|A)$.
    - C'est l'inverse de l'ordre chronologique.
    - Formule : $\frac{\text{Branche favorable } (P(B) \times P(A|B))}{\text{Totalité des branches menant à A}}$.

### B. Transmission de données (Binomiale)

Dans les annales, on transmet un octet (8 bits) + 1 bit de parité (total 9 bits).

- Proba d'erreur sur 1 bit = $p = 1/1000$.
- La variable aléatoire $N$ = nombre de bits erronés suit une loi Binomiale $\mathcal{B}(9, p)$.
- **Indépendance** : Chaque bit est indépendant des autres.

_Scénario piège du "bit de parité"_ :
On accepte le message si le nombre de 1 reçus est pair (protocole). On sait qu'on émet toujours un nombre pair de 1.

- Si 0 erreur ($N=0$) : Reçu pair (Correct).
- Si 1 erreur ($N=1$) : Reçu impair (Détecté -> Rejet).
- Si 2 erreurs ($N=2$) : Reçu pair (Incorrect mais accepté -> **Erreur non détectée**).
- La question "Quelle est la probabilité que le message soit juste sachant qu'il est accepté (pair) ?" demande :
  $$P(N=0 | N \text{ pair}) = \frac{P(N=0 \cap N \text{ pair})}{P(N \text{ pair})}$$
  Comme $0$ est pair, le numérateur est juste $P(N=0)$.
  Le dénominateur est la somme des cas pairs : $P(N=0) + P(N=2) + P(N=4)...$

## III. LOIS DISCRÈTES CLÉS

### A. Quand utiliser quoi ?

1.  **Bernoulli** : Juste une fois (Pile ou Face).
2.  **Binomiale** : On répète $n$ fois la même chose, on compte les succès.
    - _Paramètres_ : $n$ (nombre d'essais), $p$ (proba succès).
    - _Mots-clés_ : "Tirage avec remise", "Population infinie (donc proba constante)", "Indépendants".
3.  **Poisson** : Nombre d'événements dans un temps/espace continu.
    - _Paramètres_ : $\lambda$ (nombre moyen d'occurrences).
    - _Mots-clés_ : "Taux moyen", "Rare", "File d'attente", "Pannes par an".

### B. Règle de Tchebytcheff (Application)

Les annales demandent souvent d'appliquer cette règle sur des données brutes.

- Cette règle est "pessimiste" (borne inférieure). Elle marche pour **n'importe quelle distribution**, même non-normale.
- Si on vous demande "L'intervalle qui contient au moins 75% des données", on résout :
  $1 - \frac{1}{k^2} = 0.75 \Rightarrow \frac{1}{k^2} = 0.25 \Rightarrow k^2 = 4 \Rightarrow k = 2$.
  L'intervalle est $[\bar{x} - 2\sigma, \bar{x} + 2\sigma]$.

## IV. PRÉPARATION AUX CALCULS (SANS ERREUR)

- **Calculatrice** : Savoir faire les combinaisons ($nCr$) et factorielles ($!$).
- **Notation** : Toujours définir les événements (soit $A$ l'événement...) avant de calculer.
- **Cohérence** : Une probabilité est entre 0 et 1. Une variance est positive. Si vous trouvez autre chose, revérifiez.
- **Conditionnelle** : $P(A|B) + P(\bar{A}|B) = 1$. (La somme des branches sortant d'un nœud vaut 1). Mais $P(A|B) + P(A|\bar{B}) \ne 1$ !
