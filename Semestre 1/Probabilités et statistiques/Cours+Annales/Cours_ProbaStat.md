---
fontsize: 10pt
geometry:
  - top=1cm
  - bottom=1cm
  - left=1cm
  - right=1cm
---

## RECTO : STATISTIQUES DESCRIPTIVES & PROBABILITÉS FONDAMENTALES

### 1. STATISTIQUE DESCRIPTIVE (UNIVARIÉE)

| Concept                                                           | Formule Clé                                                                                     | Définition des Variables                                                                                             |
| :---------------------------------------------------------------- | :---------------------------------------------------------------------------------------------- | :------------------------------------------------------------------------------------------------------------------- |
| **Règle de Sturges** (Nb de classes)                              | $k \approx 1 + 3.322 \log_{10}(n)$                                                              | $k$ : Nombre de classes. $n$ : Taille totale de l'échantillon.                                                       |
| **Densité de fréquence** (Histogramme)                            | $d_i = \frac{n_i}{a_i}$                                                                         | $d_i$ : Densité de fréquence classe $i$. $n_i$ : Effectif de la classe $i$. $a_i$ : Amplitude ($L_{sup} - L_{inf}$). |
| **Moyenne** ($\bar{x}$)                                           | $\bar{x} = \frac{1}{n} \sum n_i x_i$ (Discret) ou $\bar{x} = \frac{1}{n} \sum n_i c_i$ (Classé) | $\bar{x}$ : Moyenne. $n$ : Taille totale. $n_i$ : Effectif classe $i$. $x_i$ : Valeur. $c_i$ : Centre de classe.     |
| **Variance** ($\boldsymbol{V}(\boldsymbol{X})$) **König-Huygens** | $V(X) = \overline{x^2} - (\bar{x})^2$                                                           | $\overline{x^2}$ : Moyenne des carrés. $(\bar{x})^2$ : Carré de la moyenne.                                          |
| **Écart-type**                                                    | $\sigma_X = \sqrt{V(X)}$                                                                        | $\sigma_X$ : Écart-type. $V(X)$ : Variance.                                                                          |
| **Coeff. Variation** (comparaison)                                | $CV = \frac{\sigma}{\bar{x}}$                                                                   | $CV$ : Coeff. de Variation. $\sigma$ : Écart-type. $\bar{x}$ : Moyenne.                                              |
| **Tchebytcheff** (Borne inférieure)                               | Proportion $\ge 1 - \frac{1}{k^2}$                                                              | $k$ : Nombre d'écarts-types $(\Delta/\sigma)$, $k > 1$.                                                              |

**Médiane et Quartiles (Interpolation Linéaire)**
$$Me = L_{inf} + \left( \frac{\mathbf{0.5} - F_{inf}}{F_{sup} - F_{inf}} \right) \times a_i$$

- $Me$ : Médiane (remplacer $\mathbf{0.5}$ par $0.25$ pour $Q_1$, $0.75$ pour $Q_3$).
- $L_{inf}$ : Borne inférieure de la classe concernée.
- $F_{inf}$ : Fréquence cumulée de la classe précédente.
- $F_{sup}$ : Fréquence cumulée de la classe concernée.
- $a_i$ : Amplitude de la classe concernée.

---

### 2. PROBABILITÉS ET COMBINATOIRE

**Analyse Combinatoire**

- **Permutations** (Ordre, tout) : $P_n = n!$
- **Arrangements** (Ordre, sous-ensemble) : $A_n^k = \frac{n!}{(n-k)!}$
- **Combinaisons** (Pas d'ordre) : $C_n^k = \binom{n}{k} = \frac{n!}{k!(n-k)!}$
  - $n$ : Nombre total d'éléments disponibles.
  - $k$ : Nombre d'éléments choisis.

**Formules Générales (Relations entre Événements)**

- **Union (Générale)** : $P(A \cup B) = P(A) + P(B) - P(A \cap B)$
  - $P(A)$ : Probabilité de l'événement $A$. $P(A \cup B)$ : Proba. que $A$ ou $B$ se réalise.
- **Probabilité Conditionnelle** : $P(A|B) = \frac{P(A \cap B)}{P(B)}$
  - $P(A|B)$ : Probabilité de $A$ sachant que $B$ s'est réalisé.
  - **Indépendance** $\iff P(A \cap B) = P(A) \times P(B)$ (ou $P(A|B) = P(A)$).

| Théorème Clé                                        | Formule Mathématique                                 | Définition des Variables                                                                                                                                                                      |
| --------------------------------------------------- | ---------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Probabilités Totales** (Calculer l'effet $A$)     | $$P(A)=\sum_i P(A \mid C_i)\,P(C_i)$$                | - $P(A)$ : probabilité totale de l’effet. <br> - $C_i$ : causes possibles formant une **partition**. <br> - $P(C_i)$ : probabilité de la cause $C_i$.                                         |
| **Théorème de Bayes** (Inverser le conditionnement) | $$P(C_k \mid A)=\frac{P(A \mid C_k)\,P(C_k)}{P(A)}$$ | - $P(C_k \mid A)$ : probabilité de la cause $C_k$ sachant l’effet $A$. <br> - $P(A)$ : probabilité totale (calculée via probabilités totales). <br> - $P(A \mid C_k)$ : proba conditionnelle. |

---

## VERSO : LOIS DE PROBABILITÉ & MÉTHODOLOGIES

### 3. VARIABLES ALÉATOIRES DISCRÈTES (V.A.D.)

| Caractéristique                   | Formule                    | Définition des Variables                                                              |
| :-------------------------------- | :------------------------- | :------------------------------------------------------------------------------------ |
| **Espérance** (Moyenne théorique) | $E(X) = \sum x_i p_i$      | $E(X)$ : Espérance. $x_i$ : Valeur de la V.A. $X$. $p_i$ : Probabilité que $X = x_i$. |
| **Variance**                      | $V(X) = E(X^2) - [E(X)]^2$ | $V(X)$ : Variance. $E(X^2)$ : Espérance des carrés.                                   |

| Loi de Probabilité | Notation               | Fonction de Masse $\boldsymbol{P}(\boldsymbol{X}=\boldsymbol{k})$ | Espérance $\boldsymbol{E}(\boldsymbol{X})$ | Variance $\boldsymbol{V}(\boldsymbol{X})$ |
| :----------------- | :--------------------- | :---------------------------------------------------------------- | :----------------------------------------- | :---------------------------------------- |
| **Binomiale**      | $\mathcal{B}(n, p)$    | $\binom{n}{k} p^k (1-p)^{n-k}$                                    | $np$                                       | $np(1-p)$                                 |
| **Poisson**        | $\mathcal{P}(\lambda)$ | $\frac{e^{-\lambda} \lambda^k}{k!}$                               | $\lambda$                                  | $\lambda$                                 |

**Définition des Variables (Lois Usuelles)**

- **Binomiale** : $n$ : Nombre d'essais indépendants. $p$ : Probabilité de succès. $k$ : Nombre de succès recherchés ($0 \le k \le n$).
- **Poisson** : $\lambda$ : Paramètre de la loi, représente le nombre moyen d'occurrences sur un intervalle donné. $k$ : Nombre d'occurrences recherchées ($k \ge 0$).
- **Approximation Binomiale/Poisson** : Utiliser $\mathcal{P}(\lambda = np)$ si $n \ge 30$, $p \le 0.1$, et $np < 15$.

### 4. LOI NORMALE (V.A. CONTINUES)

- **Centrage et Réduction** (pour utiliser la table $\mathcal{N}(0, 1)$) :
  $$Z = \frac{X - \mu}{\sigma}$$
  - $Z$ : Variable aléatoire Normale Centrée Réduite $\mathcal{N}(0, 1)$.
  - $X$ : Variable aléatoire initiale $\mathcal{N}(\mu, \sigma)$.
  - $\mu$ : Moyenne de $X$.
  - $\sigma$ : Écart-type de $X$.
- **Symétrie** : $P(Z \le -z) = 1 - P(Z \le z)$.

### 5. MÉTHODOLOGIES D'EXAMEN & CONSEILS D'EXPERT

| Problème Type                           | Étapes Clés (Logique de Résolution)                                                                                                                                                                                     | Pièges / Astuces                                                                                                                                    |
| --------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Stat. Classée** (Médiane / Quartiles) | 1. Calculer les effectifs cumulés $N_i$. <br> 2. Trouver la classe où $N_i$ dépasse 50% (ou 25%, 75%). <br> 3. Utiliser la formule d’interpolation (règle de trois).                                                    | **Piège :** Ne pas confondre $n_i$ (effectif) et $N_i$ (effectif cumulé). <br> Toujours utiliser le centre de classe $c_i$ pour moyenne / variance. |
| **Bayes / Probabilités Totales**        | 1. Définir les causes $C_i$ et l’effet $A$. <br> 2. Construire l’arbre pondéré. <br> 3. Calculer $P(A)$ par la formule des probabilités totales. <br> 4. Appliquer Bayes : $$P(C_k \mid A)=\frac{P(A\cap C_k)}{P(A)}.$$ | **Astuce :** Le numérateur de Bayes correspond à **une seule branche** : $P(C_k)\,P(A \mid C_k)$.                                                   |
| **Binomiale / Poisson**                 | 1. Identifier $n,p$ (Binomiale) ou $\lambda$ (Poisson). <br> 2. Reformuler : “au moins $k$” → $1 - P(X < k)$ ; “au plus $k$” → $P(X \le k)$. <br> 3. Si $n$ grand et $p$ petit → approximation Poisson.                 | **Raccourci :** $P(\text{au moins 1 succès}) = 1 - P(X=0)$.                                                                                         |
| **Conditionnelles sur V.A.**            | Formule : $$P(A \mid B)=\frac{P(A\cap B)}{P(B)}.$$ <br> Si $A=\{X=0\}$ et $B=\{X\text{ pair}\}$ alors $A \subset B$, donc $A\cap B = A$. <br> Dénominateur : $P(B)=P(0)+P(2)+P(4)+\dots$                                | **Expert :** Si $A \subset B$, alors $P(A\cap B)=P(A)$.                                                                                             |
| **Tchebycheff**                         | 1. Calculer $k = \Delta / \sigma$ (distance / écart-type). <br> 2. La proportion minimale dans l’intervalle est : $$1 - \frac{1}{k^2}.$$                                                                                | **Attention :** Le résultat n’est valable que si $k > 1$.                                                                                           |

---

# VERSION 2 : COURS CONDENSÉ & DÉTAILLÉ

Cette version reprend les informations de la version 1 en ajoutant le contexte et les explications nécessaires pour une révision en profondeur avant l'examen.

## I. STATISTIQUE DESCRIPTIVE AVANCÉE

### A. Interpolation Linéaire (Médiane/Quartiles)

L'interpolation linéaire est indispensable pour les données continues regroupées en classes. Elle repose sur l'hypothèse de la **répartition uniforme** des individus au sein de la classe considérée.

**Processus Logique (Médiane)** :

1.  On cherche la classe $[L_{inf}, L_{sup}[$ où la **Fréquence Cumulée** ($F$) passe de moins de $0.5$ à plus de $0.5$.
2.  La Médiane ($Me$) est égale à la **borne inférieure** ($L_{inf}$) plus la fraction de l'amplitude ($a_i$) parcourue pour atteindre la fréquence $0.5$.
    $$Me = L_{inf} + \left( \frac{\text{Fréquence à atteindre} - F_{inf}}{\text{Fréquence de la classe}} \right) \times a_i$$

### B. Théorème de König-Huygens

**Formule :** $V(X) = \overline{x^2} - (\bar{x})^2$

- **Justification :** Cette formule permet d'éviter les calculs longs et les erreurs d'arrondi engendrés par l'utilisation de la moyenne dans la formule de définition $\sum (x_i - \bar{x})^2$. Elle est la méthode de calcul **obligatoire** en examen.

## II. PROBABILITÉS : LE CONTEXTE DES THÉORÈMES

### A. La Logique du Théorème de Bayes

Le Théorème de Bayes est l'outil pour remonter à la **cause** après avoir observé un **effet**.

1.  **Probabilité Totale (Dénominateur)** : $P(A) = \sum P(A|C_i)P(C_i)$. Elle représente la probabilité totale de l'effet $A$ (ex: « probabilité d'une panne »), en sommant les probabilités d'arriver à $A$ par chaque chemin possible ($C_1, C_2, \dots$).
2.  **Bayes (Numérateur)** : $P(C_k|A) = \frac{P(A \cap C_k)}{P(A)}$. Le numérateur $P(A \cap C_k)$ est la probabilité que la cause $C_k$ et l'effet $A$ se réalisent simultanément. C'est le produit $P(C_k) \times P(A|C_k)$.

**Exemple Annale (Fondations)** : Soit $A$ = Incapacité à supporter la charge, $B$ = Tassement excessif. On connaît $P(A)$, $P(B)$, $P(A|B)$. On peut en déduire $P(A \cap B) = P(A|B) \times P(B)$.

### B. Indépendance et Probabilités Composées

- **Probabilités Composées (cas général)** : $P(A \cap B) = P(A|B)P(B) = P(B|A)P(A)$.
- **Indépendance (raccourci)** : Si $A$ et $B$ sont indépendants, alors $P(A \cap B) = P(A) P(B)$.

## III. LOIS DE PROBABILITÉ CLÉS

### A. Loi Binomiale $\mathcal{B}(n, p)$ (Répétition de Bernoulli)

- **Critères d'application** : $n$ essais, **indépendants**, avec **deux issues** (Succès/Échec), et la probabilité $p$ est **constante** à chaque essai (cas d'une population très grande ou d'un tirage avec remise).
- **Utilisation** : Compter le nombre $k$ de succès.
- **Exemple (Annales)** : Transmission de bits (chaque bit est un essai indépendant, probabilité d'erreur $p$ constante).

### B. Loi de Poisson $\mathcal{P}(\lambda)$ (Événements Rares)

- **Critères d'application** : Modéliser le **nombre** d'événements sur un intervalle de temps ou d'espace. Les événements sont rares et le nombre moyen ($\lambda$) est connu.
- **Utilisation** : Contrôle qualité (nombre de défauts), file d'attente (nombre d'arrivées).
- **Théorème Central Limite (Pré-requis pour Lois Continues - non exigé ici)** : Pour $n$ suffisamment grand (généralement $n \ge 30$), une somme/moyenne de V.A. indépendantes (quelles que soient leurs lois initiales) tend vers une Loi Normale.

## IV. RÈGLES ET ERREURS À ÉVITER

| Règle/Astuce                      | Description                                                                                                                                                                                           |
| :-------------------------------- | :---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Simplification Combinatoire**   | $\binom{n}{0} = 1$ et $\binom{n}{n} = 1$. $\binom{n}{1} = n$. Très utile pour calculer $P(X=0)$ ou $P(X=n)$ en Binomiale.                                                                             |
| **Calcul des "Au Moins"**         | $P(X \ge k)$ est souvent plus simple à calculer via son complémentaire : $1 - P(X < k)$. Ex: $P(X \ge 1) = 1 - P(X=0)$.                                                                               |
| **Vérification de Cohérence**     | Une probabilité est toujours dans $[0, 1]$. Une variance est toujours $\ge 0$. L'espérance/moyenne se situe au centre des données.                                                                    |
| **Classes à Amplitudes Inégales** | Lors d'un histogramme, si les amplitudes $a_i$ sont différentes, c'est la **densité** $d_i = n_i/a_i$ qui donne la hauteur du rectangle (car l'aire est $d_i \times a_i = n_i$).                      |
| **Tchebytcheff vs Normale**       | Tchebytcheff donne un minimum ($1 - 1/k^2$), valable pour TOUTE loi. La Loi Normale donne la valeur exacte (ex: $95\%$ dans $[\mu - 1.96\sigma ; \mu + 1.96\sigma]$), uniquement pour la Loi Normale. |
