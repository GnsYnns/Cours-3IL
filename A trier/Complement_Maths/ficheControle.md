---
geometry:
  - a4paper
  - margin=0.8cm
fontsize: 10pt
linestretch: 1.0
classoption:
  - twocolumn
  - fleqn
header-includes:
  - \setlength{\parskip}{0pt}
  - \setlength{\parindent}{1em}
  # --- SÉPARATION DES COLONNES ---
  - \setlength{\columnseprule}{0.4pt}
  - \setlength{\columnsep}{0.8cm}
  # --- PAQUETS ---
  - \usepackage{float}
  - \usepackage{longtable}
  - \usepackage{graphicx}

  # --- CORRECTIF TABLEAU (CRITIQUE : NE PAS TOUCHER AUX GUILLEMETS) ---
  - '\let\origlongtable\longtable'
  - '\let\endoriglongtable\endlongtable'
  - '\renewenvironment{longtable}[2][]{\renewcommand{\endhead}{}\renewcommand{\endfirsthead}{}\renewcommand{\endfoot}{}\renewcommand{\endlastfoot}{}\begin{table}[H]\centering\footnotesize\begin{tabular}{#2}}{\end{tabular}\end{table}}'
---

## 1. NOMBRES COMPLEXES ($\mathbb{C}$)

### Formes et Conversions

- **Algébrique :** $z = x + iy$ avec $x, y \in \mathbb{R}$.
- **Module :** $|z| = \sqrt{x^2+y^2}$. **Conjugué :** $\bar{z} = x - iy$. $|z|^2 = z\bar{z}$.
- **Trigonométrique :** $z = r(\cos\theta + i\sin\theta)$ où $r=|z|$ et $\theta = \arg(z) [2\pi]$.
  - $\cos\theta = x/r$, $\sin\theta = y/r$.
- **Exponentielle :** $z = re^{i\theta}$.
  - **Propriétés :** $e^{i\theta}e^{i\theta'} = e^{i(\theta+\theta')}$ | $\frac{e^{i\theta}}{e^{i\theta'}} = e^{i(\theta-\theta')}$ | $(e^{i\theta})^n = e^{in\theta}$.
  - **Euler :** $\cos\theta = \frac{e^{i\theta}+e^{-i\theta}}{2}$, $\sin\theta = \frac{e^{i\theta}-e^{-i\theta}}{2i}$.
  - **Moivre :** $(\cos\theta + i\sin\theta)^n = \cos(n\theta) + i\sin(n\theta)$.

### Méthodes de Résolution (Vu dans les annales)

**1. Équations du 2nd degré ($az^2+bz+c=0$)**

Calculer $\Delta = b^2 - 4ac$.

- **Si $\Delta \in \mathbb{R}, \Delta < 0$ :** $z_{1,2} = \frac{-b \pm i\sqrt{|\Delta|}}{2a}$.
- **Si $\Delta \in \mathbb{C}$ (ex: $\Delta = 15+8i$) :** Chercher $\delta = x+iy$ tel que $\delta^2 = \Delta$.
  - Résoudre le système : $\begin{cases} x^2-y^2 = \text{Re}(\Delta) \\ x^2+y^2 = |\Delta| \\ 2xy = \text{Im}(\Delta) \end{cases}$.

**2. Racines n-ièmes ($z^n = A$)**

1.  Écrire $A$ sous forme exponentielle $A = \rho e^{i\phi}$.
2.  Les solutions sont $z_k = \sqrt[n]{\rho} e^{i(\frac{\phi}{n} + \frac{2k\pi}{n})}$ avec $k \in \{0, ..., n-1\}$.
    - _Astuce :_ Pour $(z-i)^3=1$, poser $Z=z-i$.

**3. Valeurs exactes $\cos/ \sin$**
Calculer le quotient $\frac{z_1}{z_2}$ sous deux formes : algébrique et exponentielle, puis identifier parties réelles et imaginaires.

## 2. CERCLE TRIGONOMÉTRIQUE (Mémo visuel)

Imaginer le cercle.

- **Axes :** Cosinus (horizontal), Sinus (vertical).
- **Valeurs remarquables (1er quadrant) :**
  - $0$: (1, 0)
  - $\pi/6$ (30°): $(\frac{\sqrt{3}}{2}, \frac{1}{2})$
  - $\pi/4$ (45°): $(\frac{\sqrt{2}}{2}, \frac{\sqrt{2}}{2})$
  - $\pi/3$ (60°): $(\frac{1}{2}, \frac{\sqrt{3}}{2})$
  - $\pi/2$ (90°): (0, 1)

## 3. DÉRIVÉES ET PRIMITIVES (Tableau 3-en-1)

_Lecture :_ Dériver $\to$ Gauche. Intégrer (Primitive) $\to$ Droite.

| Dérivée $f'(x)$ (Sens $\leftarrow$) | **Fonction $f(x)$** (Sens $\rightarrow$) | Primitive $F(x)$ (+ Cste) |
| :---------------------------------- | :--------------------------------------: | :------------------------ |
| $n x^{n-1}$                         |         **$x^n$** ($n \neq -1$)          | $\frac{x^{n+1}}{n+1}$     |
| $-\frac{1}{x^2}$                    |            **$\frac{1}{x}$**             | $\ln\|x\|$                |
| $-\frac{n}{x^{n+1}}$                |       **$\frac{1}{x^n} = x^{-n}$**       | $\frac{-1}{(n-1)x^{n-1}}$ |
| $\frac{1}{2\sqrt{x}}$               |              **$\sqrt{x}$**              | $\frac{2}{3}x\sqrt{x}$    |
| $e^x$                               |                **$e^x$**                 | $e^x$                     |
| $\frac{1}{x}$                       |           **$\ln(x)$** ($x>0$)           | $x\ln x - x$              |
| $\cos x$                            |               **$\sin x$**               | $-\cos x$                 |
| $-\sin x$                           |               **$\cos x$**               | $\sin x$                  |
| **COMPOSÉES :**                     |                                          |                           |
| $u'e^u$                             |                **$e^u$**                 | $e^u$                     |
| $\frac{u'}{u}$                      |              **$\ln\|u\|$**              | ---                       |
| $n u' u^{n-1}$                      |                **$u^n$**                 | $\frac{u^{n+1}}{n+1}$     |

### Formules de Dérivation (Composées)

- $(u+v)' = u' + v'$
- $(uv)' = u'v + uv'$
- $(\frac{u}{v})' = \frac{u'v - uv'}{v^2}$
- $(u^n)' = n u' u^{n-1}$
- $(\sqrt{u})' = \frac{u'}{2\sqrt{u}}$

### Étude de Variation

Signe de $f'(x)$ donne le Sens de variation de $f$.

- $f'(x) > 0 \Rightarrow f$ croissante ($\nearrow$).
- $f'(x) < 0 \Rightarrow f$ décroissante ($\searrow$).
- $f'(x) = 0 \Rightarrow$ Extrémum local (Max/Min).

## 4. ÉTUDE DE FONCTIONS & LIMITES

### Méthodologie "Tableau de Variations"

1.  **Domaine ($D_f$) :** Exclure les valeurs annulant le dénominateur ($1/0$) ou argument du Log $\le 0$.
2.  **Parité :** Si $f(-x)=f(x)$ (paire, axe symétrie Oy). Si $f(-x)=-f(x)$ (impaire, centre symétrie O).
3.  **Dérivée & Signe :** Factoriser $f'(x)$ au max. Faire un tableau de signes.
    - $f'(x) > 0 \Rightarrow f$ croissante $\nearrow$.
    - $f'(x) < 0 \Rightarrow f$ décroissante $\searrow$.

### Limites et Formes Indéterminées (FI)

**4 FI :** $\frac{\infty}{\infty}$, $\frac{0}{0}$, $\infty - \infty$, $0 \times \infty$.

**Techniques de levée de FI :**

- **Polynômes/Fractions ($\infty/\infty$) :** Factoriser par le terme de plus haut degré (le "chef").
  - Ex: $\frac{x^2+1}{x^2-4} = \frac{x^2(1+1/x^2)}{x^2(1-4/x^2)} \to 1$.
- **Croissances Comparées (en $+\infty$) :** $e^x \gg x^n \gg \ln x$.
  - $\lim \frac{e^x}{x^n} = +\infty$, $\lim \frac{\ln x}{x^n} = 0$, $\lim x^n e^{-x} = 0$.

## 5. LOGARITHME & EXPONENTIELLE

### Formules Clés

- $\ln(e^x) = x$ et $e^{\ln x} = x$ (pour $x>0$).
- $\ln(ab) = \ln a + \ln b$ | $\ln(a/b) = \ln a - \ln b$ | $\ln(a^n) = n\ln a$.
- $e^{a+b} = e^a e^b$ | $e^{a-b} = e^a / e^b$ | $(e^a)^n = e^{na}$.

### Équations Types (Vu en 2024)

- **Logarithme :** $\ln(A(x)) = \ln(B(x)) \iff A(x) = B(x)$.
  - **Condition d'existence :** Vérifier que $A(x)>0$ et $B(x)>0$ à la fin !.
- **Exponentielle (Type quadratique) :** $e^{2x} + 4e^x - 5 = 0$.
  - Poser $X = e^x$. Résoudre $X^2 + 4X - 5 = 0$.
  - Revenir à $x$ : $x = \ln(X)$. Rejeter si $X \le 0$ !.

## 6. INTÉGRATION

### Théorème Fondamental

$\int_{a}^{b} f(x) dx = [F(x)]_{a}^{b} = F(b) - F(a)$

### Techniques Avancées (Essentielles pour l'examen)

**1. Formes de référence (Reconnaissance)**

- $\int \frac{u'}{u^n} dx \to$ voir tableau (ex: $\int \frac{3x}{(x^2+1)^2} dx$ avec $u=x^2+1$).
- $\int u'e^u dx = e^u$.

**2. Décomposition en éléments simples (Fonctions Rationnelles)**
Pour $f(x) = \frac{P(x)}{(x-1)(x+3)^2}$, écrire $f#include <stdio.h>
#include <stdlib.h>
#include <string.h>

// 1. Définition du maillon (caractère)
typedef struct MaillonChar {
char lettre;
struct MaillonChar\* suivant;
} MaillonChar;

// Fonction utilitaire pour ajouter un caractère à la fin de la liste
void ajouter_fin_char(MaillonChar\*_ tete, char c) {
MaillonChar_ nouveau = malloc(sizeof(MaillonChar));
nouveau->lettre = c;
nouveau->suivant = NULL;

    if (*tete == NULL) {
        *tete = nouveau;
    } else {
        MaillonChar* temp = *tete;
        while (temp->suivant != NULL) {
            temp = temp->suivant;
        }
        temp->suivant = nouveau;
    }

}

// Fonction pour afficher la liste
void afficher_liste_char(MaillonChar* tete) {
MaillonChar* temp = tete;
while (temp != NULL) {
printf("%c", temp->lettre); // Affiche le #include <stdio.h>
#include <stdlib.h>
#include <string.h>

// 1. Définition du maillon (caractère)
typedef struct MaillonChar {
char lettre;
struct MaillonChar\* suivant;
} MaillonChar;

// Fonction utilitaire pour ajouter un caractère à la fin de la liste
void ajouter_fin_char(MaillonChar\*_ tete, char c) {
MaillonChar_ nouveau = malloc(sizeof(MaillonChar));
nouveau->lettre = c;
nouveau->suivant = NULL;

    if (*tete == NULL) {
        *tete = nouveau;
    } else {
        MaillonChar* temp = *tete;
        while (temp->suivant != NULL) {
            temp = temp->suivant;
        }
        temp->suivant = nouveau;
    }

}

// Fonction pour afficher la liste
void afficher_liste_char(MaillonChar* tete) {
MaillonChar* temp = tete;
while (temp != NULL) {
printf("%c", temp->lettre); // Affiche le caractère
temp = temp->suivant;
}
printf("\n");
}

int main() {
MaillonChar* maListe = NULL;
char* message = "Hello World!";

    // Création de la liste en parcourant la chaîne
    for (int i = 0; i < strlen(message); i++) {
        ajouter_fin_char(&maListe, message[i]);
    }

    // Affichage
    printf("Contenu de la liste de caractères : ");
    afficher_liste_char(maListe);

    // Note : Dans un vrai programme, n'oubliez pas de libérer la mémoire (free) ici.
    return 0;

}caractère
temp = temp->suivant;
}
printf("\n");
}

int main() {
MaillonChar* maListe = NULL;
char* message = "Hello World!";

    // Création de la liste en parcourant la chaîne
    for (int i = 0; i < strlen(message); i++) {
        ajouter_fin_char(&maListe, message[i]);
    }

    // Affichage
    printf("Contenu de la liste de caractères : ");
    afficher_liste_char(maListe);

    // Note : Dans un vrai programme, n'oubliez pas de libérer la mémoire (free) ici.
    return 0;

}(x) = \frac{a}{x-1} + \frac{b}{x+3} + \frac{c}{(x+3)^2}$.

- Mettre au même dénominateur et identifier les coefficients avec le numérateur d'origine pour trouver $a, b, c$.
- Intégrer chaque terme séparément ($\ln$ ou puissance).

**3. Intégration par Parties (IPP)**
Formule : $\int_{a}^{b} u(x)v'(x) dx = [u(x)v(x)]_{a}^{b} - \int_{a}^{b} u'(x)v(x) dx$.

- _Choix de u :_ Priorité **ALPES** (Arc, **L**og, **P**olynôme, **E**xp, **S**in/Cos).
  - Ex: $\int x e^x dx \to$ poser $u=x$ (Polynôme) et $v'=e^x$ (Exp).
- _Astuce :_ Parfois besoin de faire 2 IPP successives.

**4. Changement de Variable (CdV)**
Pour calculer $I = \int_{a}^{b} f(x) dx$ en posant $u = \phi(x)$ :

1.  **Différentielle :** Calculer $du = \phi'(x) dx \Rightarrow dx = \frac{du}{\phi'(x)}$.
2.  **Bornes :** Si $x=a \to u=\phi(a)$ et si $x=b \to u=\phi(b)$.
3.  **Substituer :** Tout remplacer en fonction de $u$.
    - Ex (2023) : $\int x^2\sqrt{1+x^3}dx$ avec $u=x^3 \Rightarrow du=3x^2dx$.
    - Ex (2024) : $t = 1+\sqrt{x}$ pour éliminer les racines.

### CHECK-LIST "ANTI-ERREURS STUPIDES"

1.  **Complexes :** $\sqrt{\Delta}$ a deux valeurs opposées. Ne pas oublier le double produit $(a+ib)^2$.
2.  **Dérivées :** $(u/v)'$ commence par $u'v$. Le dénominateur est au carré.
3.  **Primitives :** primitive de $1/x^2$ est $-1/x$ (signe !). Primitive de $\sin$ est $-\cos$.
4.  **Intégrales :** Ne pas inverser $F(b) - F(a)$. Si CdV, changer les bornes !
5.  **Rédaction :** Toujours justifier le signe de la dérivée ("car un carré est toujours positif...").

## Ajout mineure

### 1. Nombres Complexes (Addition de Formules de Base)

Pour les calculs rapides, une formule de base qui est parfois utile :

- Ajouter la formule pour le module d'un quotient et d'une puissance :
  - $|\frac{z}{z'}| = \frac{|z|}{|z'|}$
  - $|z^n| = |z|^n$

### 2. Étude de Fonctions & Limites (Clarté sur les Asymptotes)

- **Asymptotes :**
  - $\lim_{x\to \pm\infty} f(x) = L \implies$ **Asymptote Horizontale** $y=L$.
  - $\lim_{x\to a} f(x) = \pm\infty \implies$ **Asymptote Verticale** $x=a$. (Ceci justifie les discontinuités dans vos tableaux de variation, comme en $x=2$ et $x=-2$ dans les annales).

### 3. Logarithmes et Exponentielles (Domaine de Définition)

Il est bon de rappeler les domaines de définition des fonctions elles-mêmes :

- **Domaines de Définition :**
  - $\text{Dom}(\ln x) = ]0, +\infty[$.
  - $\text{Dom}(e^x) = \mathbb{R}$.

### 4. Intégration (Détail sur la Décomposition en Éléments Simples)

- **Primitive de Base :**
  - $\int \frac{1}{x-a} dx = \ln|x-a| + C$.
  - _(Justification : la valeur absolue est essentielle pour les domaines d'intégration qui traversent des singularités, même si dans l'exercice d'annales le domaine était $]1, +\infty[$ où $|x-1|=x-1$)._

\vfill
\begin{center}
\includegraphics[width=0.95\linewidth]{licensed-image.jpeg}
\end{center}
