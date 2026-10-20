# Régénère le notebook 03 — exécuter avec : ../.venv/bin/python _build_03.py
import nbformat as nbf

nb = nbf.v4.new_notebook()
C = []
md = lambda s: C.append(nbf.v4.new_markdown_cell(s))
code = lambda s: C.append(nbf.v4.new_code_cell(s))

md(r"""# Aide-mémoire 03 — Interpolation

**Problème :** $f$ connue en $n+1$ points distincts $x_0,\dots,x_n$ → trouver le **unique** polynôme $P_n$ de degré $\le n$ tel que $P_n(x_i) = f(x_i)$.

**Sommaire :**
1. Lagrange (forme directe)
2. Newton / différences divisées
3. Phénomène de Runge
4. Abscisses de Tchebychev (annale 2025)
5. Polynômes de Bernstein (annale 2025) + Bézier *(non vu)*
6. Interpolation d'Hermite *(non vu)*
7. Splines *(non vu)*
8. Algorithme de Neville *(non vu)*
9. Mesure de l'erreur""")

code("""# Imports
import math
import numpy as np
import matplotlib.pyplot as plt
import scipy.interpolate""")

md(r"""## 1. Polynôme de Lagrange

$$P_n(x) = \sum_{i=0}^{n} f(x_i)\,L_i(x), \qquad L_i(x) = \prod_{\substack{k=0 \\ k \ne i}}^{n} \frac{x - x_k}{x_i - x_k}$$

Les $L_i$ sont les **polynômes de base de Lagrange** : $L_i(x_j) = \delta_{ij}$. Calcul manuel type exam : avec 3 points, calculer les 3 polynômes $L_i$ puis combiner.""")

code("""def lagrange(x, x_i, f_i):
    '''Évalue le polynôme d'interpolation de Lagrange en x.'''
    n = len(x_i)
    P = 0.0
    for i in range(n):
        L = 1.0
        for k in range(n):
            if k != i:
                L *= (x - x_i[k]) / (x_i[i] - x_i[k])
        P += f_i[i] * L
    return P

# Exemple : f(x) = sqrt(2+x) en 0, 1, 2
f = lambda x: np.sqrt(2 + x)
x_i = np.array([0., 1., 2.]); f_i = f(x_i)
x = np.linspace(-0.5, 2.5, 200)
plt.plot(x, f(x), label='f(x)')
plt.plot(x, [lagrange(t, x_i, f_i) for t in x], '--', label='P2 Lagrange')
plt.plot(x_i, f_i, 'ro'); plt.legend(); plt.grid(True); plt.show()""")

md(r"""## 2. Formule de Newton — différences divisées

Même polynôme, autre écriture (plus efficace, incrémentale) :
$$P_n(x) = \sum_{i=0}^{n} f[x_0,\dots,x_i] \prod_{k=0}^{i-1}(x - x_k)$$
avec les **différences divisées** : $f[x_i] = f(x_i)$ et $f[x_0,\dots,x_k] = \dfrac{f[x_1,\dots,x_k] - f[x_0,\dots,x_{k-1}]}{x_k - x_0}$.

Le tableau triangulaire des différences divisées donne les coefficients sur sa **diagonale**.""")

code("""def coeff_Newton(f_xi, x_i):
    '''Coefficients a_i = f[x_0,...,x_i] (diagonale du tableau des différences divisées).'''
    n = len(x_i)
    F = [[0.0] * n for _ in range(n)]
    for i in range(n):
        F[i][0] = f_xi[i]
    for i in range(n):
        for j in range(1, i + 1):
            F[i][j] = (F[i][j-1] - F[i-1][j-1]) / (x_i[i] - x_i[i-j])
    return [F[i][i] for i in range(n)]

def p_n_newton(x, x_i, a_i):
    '''Évalue le polynôme de Newton en x (forme naïve).'''
    somme = 0
    for i in range(len(x_i)):
        produit = 1
        for k in range(i):
            produit *= (x - x_i[k])
        somme += a_i[i] * produit
    return somme

def p_n_newton_horner(x, x_i, a_i):
    '''Évaluation optimisée (schéma de Horner sur la forme de Newton), O(n).'''
    P = a_i[-1]
    for i in range(len(a_i) - 2, -1, -1):
        P = P * (x - x_i[i]) + a_i[i]
    return P

x_i = np.array([0., 1., 2.]); f_i = f(x_i)
a = coeff_Newton(f_i, x_i)
print("coeffs :", a)
print("naïf   :", p_n_newton(1.5, x_i, a), "| Horner :", p_n_newton_horner(1.5, x_i, a), "| Lagrange :", lagrange(1.5, x_i, f_i))""")

md(r"""## 3. Phénomène de Runge

Avec des points **équirépartis**, augmenter $n$ ne garantit **pas** la convergence : le polynôme oscille fortement près des bords (exemple type : $f(x) = \frac{1}{1+x^2}$ sur $[-5,5]$).""")

code("""def runge(x):
    return 1 / (1 + x**2)

a, b = -5, 5
x = np.linspace(a, b, 400)
plt.figure(figsize=(9, 5))
plt.plot(x, runge(x), 'k', lw=2, label='f(x)')
for n in [5, 9, 13]:
    x_i = np.linspace(a, b, n); f_i = runge(x_i)
    coefs = coeff_Newton(f_i, x_i)
    plt.plot(x, [p_n_newton_horner(t, x_i, coefs) for t in x], '--', label=f'P_{{{n-1}}}')
    plt.plot(x_i, f_i, 'o', ms=4)
plt.ylim(-2, 2); plt.legend(); plt.grid(True); plt.title('Phénomène de Runge (noeuds équirépartis)')
plt.show()""")

md(r"""## 4. Abscisses de Tchebychev (annale 2025)

**Remède à Runge :** concentrer les points vers les bords avec les racines du polynôme de Tchebychev :
$$x_i = \frac{a+b}{2} + \frac{b-a}{2}\cos\!\left(\frac{(2i-1)\pi}{2n}\right), \quad i = 1,\dots,n$$

⚠️ Indices **de 1 à n** dans la formule de l'énoncé.""")

code("""def abscisses_tchebychev(a, b, n):
    return np.array([(a + b) / 2 + (b - a) / 2 * np.cos((2*i - 1) * np.pi / (2*n)) for i in range(1, n + 1)])

x = np.linspace(-1, 1, 400)
f_runge = lambda t: 1 / (1 + 10 * t**2)   # fonction de l'annale 2025
n = 10
for nom, x_i in [("équiréparties", np.linspace(-1, 1, n)), ("Tchebychev", abscisses_tchebychev(-1, 1, n))]:
    coefs = coeff_Newton(f_runge(x_i), x_i)
    plt.plot(x, [p_n_newton_horner(t, x_i, coefs) for t in x], label=nom)
    plt.plot(x_i, f_runge(x_i), 'o', ms=4)
plt.plot(x, f_runge(x), 'k', lw=2, label='f(x)')
plt.legend(); plt.grid(True); plt.ylim(-0.5, 1.5); plt.show()""")

md(r"""## 5. Polynômes de Bernstein (annale 2025)

Pour $f$ continue sur $[0,1]$ :
$$B_n(f)(x) = \sum_{k=0}^{n} \binom{n}{k}\, f\!\left(\frac{k}{n}\right) x^k (1-x)^{n-k}$$

- $\binom{n}{k}$ se calcule avec `math.comb(n, k)`
- Théorème : $(B_n(f))$ converge **uniformément** vers $f$ sur $[0,1]$
- **Attention :** ce n'est pas une interpolation — les $B_n$ ne passent pas par les points.""")

code("""def bernstein(n, f, x):
    return sum(math.comb(n, k) * f(k / n) * x**k * (1 - x)**(n - k) for k in range(n + 1))

x = np.linspace(0, 1, 300)
plt.plot(x, f_runge(x), 'k', lw=2, label='f(x)')
for n in [2, 10, 20]:
    plt.plot(x, [bernstein(n, f_runge, t) for t in x], '--', label=f'B{n}')
plt.legend(); plt.grid(True); plt.show()""")

md(r"""### 5 bis. Courbes de Bézier *(non vu)*

Même base de Bernstein, autre usage : on remplace $f(k/n)$ par des **points de contrôle** $P_k$ (vecteurs !) :
$$B(t) = \sum_{k=0}^{n} \binom{n}{k} P_k\, t^k (1-t)^{n-k}, \quad t \in [0,1]$$
La courbe part de $P_0$, arrive à $P_n$, et est « attirée » par les points intermédiaires (sans les traverser). Base de toute la CAO graphique.""")

code("""def bezier(points, t):
    '''Courbe de Bézier : points = np.array de points de contrôle (n+1, dim).'''
    P = np.asarray(points, dtype=float)
    n = len(P) - 1
    B = np.zeros(P.shape[1])
    for k in range(n + 1):
        B += math.comb(n, k) * t**k * (1 - t)**(n - k) * P[k]
    return B

ctrl = np.array([[0., 0.], [1., 2.], [3., 2.], [4., 0.]])
t = np.linspace(0, 1, 200)
courbe = np.array([bezier(ctrl, ti) for ti in t])
plt.plot(courbe[:, 0], courbe[:, 1], 'b', label='Courbe de Bézier')
plt.plot(ctrl[:, 0], ctrl[:, 1], 'ro--', label='Points de contrôle')
plt.legend(); plt.grid(True); plt.show()""")

md(r"""## 6. Interpolation d'Hermite *(non vu)*

On impose en plus les **dérivées** : trouver $P$ de degré $\le 2n+1$ tel que $P(x_i) = f(x_i)$ et $P'(x_i) = f'(x_i)$. Forme cubique sur $[x_i, x_{i+1}]$ avec $h = x_{i+1} - x_i$ :
$$P(x) = f_i\,H_0(t) + f_{i+1}\,H_1(t) + h\,(f'_i\,K_0(t) + f'_{i+1}\,K_1(t)), \quad t = \frac{x - x_i}{h}$$
$H_0 = 2t^3-3t^2+1$, $H_1 = -2t^3+3t^2$, $K_0 = t^3-2t^2+t$, $K_1 = t^3-t^2$. En pratique : `scipy.interpolate.CubicHermiteSpline`.""")

code("""# Hermite via scipy
xs = np.array([0., 1., 2.])
hs = scipy.interpolate.CubicHermiteSpline(xs, f(xs), 1 / (2 * np.sqrt(2 + xs)))
x = np.linspace(0, 2, 200)
plt.plot(x, f(x), 'k', label='f')
plt.plot(x, hs(x), '--', label='Hermite')
plt.plot(xs, f(xs), 'ro'); plt.legend(); plt.grid(True); plt.show()""")

md(r"""## 7. Splines *(non vu)*

Plutôt qu'un seul polynôme de haut degré : un polynôme de bas degré **par intervalle**, raccordé avec continuité (spline cubique : $C^2$). Élimine le phénomène de Runge. `scipy.interpolate.CubicSpline` ou `interp1d` (spline linéaire).""")

code("""x_i = np.linspace(-5, 5, 15); f_i = runge(x_i)
cs = scipy.interpolate.CubicSpline(x_i, f_i)
sl = scipy.interpolate.interp1d(x_i, f_i, kind='linear')
x = np.linspace(-5, 5, 400)
plt.plot(x, runge(x), 'k', lw=2, label='f')
plt.plot(x, cs(x), label='spline cubique')
plt.plot(x, sl(x), '--', label='spline linéaire')
plt.plot(x_i, f_i, 'ro'); plt.legend(); plt.grid(True); plt.show()""")

md(r"""## 8. Algorithme de Neville *(non vu)*

Évalue $P_n(x)$ en **un** point $x$ donné sans calculer de coefficients, par récurrence sur les polynômes partiels $P_{i,j}$ (interpolation sur les points $i..j$) :
$$P_{i,i} = f(x_i), \qquad P_{i,j}(x) = \frac{(x - x_i)\,P_{i+1,j}(x) - (x - x_j)\,P_{i,j-1}(x)}{x_j - x_i}$$
$P_{0,n}(x)$ est la valeur cherchée — utile si l'énoncé donne un tableau à remplir.""")

code("""def neville(x, x_i, f_i):
    '''Valeur en x du polynôme d'interpolation par récurrence de Neville.'''
    n = len(x_i)
    P = [float(v) for v in f_i]
    for j in range(1, n):
        for i in range(n - j):
            P[i] = ((x - x_i[i+j]) * P[i] - (x - x_i[i]) * P[i+1]) / (x_i[i] - x_i[i+j])
    return P[0]

x_i = np.array([0., 1., 2.]); f_i = f(x_i)
print("Neville :", neville(1.5, x_i, f_i), "| Lagrange :", lagrange(1.5, x_i, f_i), "| f(1.5) :", f(1.5))""")

md(r"""## 9. Mesure de l'erreur

$$E_n = \max_{x \in [a,b]} |f(x) - P_n(x)|$$
En pratique : évaluer sur une grille fine de points de test. Avec équirépartis → explose (Runge) ; avec Tchebychev ou splines → décroît.""")

code("""x_test = np.linspace(-5, 5, 500)
for n in [5, 9, 13, 17]:
    x_i = np.linspace(-5, 5, n); f_i = runge(x_i)
    coefs = coeff_Newton(f_i, x_i)
    E = np.max(np.abs(runge(x_test) - np.array([p_n_newton_horner(t, x_i, coefs) for t in x_test])))
    print(f"n={n:2d}  E_n (équirépartis) = {E:.4f}")""")

md(r"""## Récapitulatif

| Méthode | Idée | Points forts | Pièges |
|---|---|---|---|
| Lagrange | $\sum f_i L_i$ | simple, calcul manuel | $O(n^2)$, pas incrémental |
| Newton | différences divisées | incrémental, Horner $O(n)$ | — |
| Tchebychev | abscisses en cos | tue le phénomène de Runge | indices 1..n |
| Bernstein | $\sum \binom nk f(k/n) x^k(1-x)^{n-k}$ | convergence uniforme | pas une interpolation ! |
| Hermite | impose aussi $f'$ | plus lisse | besoin des dérivées |
| Splines | polynôme par morceaux | stable, pas de Runge | pas un seul polynôme |

**Réflexes :** pour "que pouvez-vous dire de la qualité" → observer les oscillations aux bords, comparer visuellement à $f$, mentionner Runge/Tchebychev.""")

nb.cells = C
nb.metadata["kernelspec"] = {"display_name": "Python 3 (ipykernel)", "language": "python", "name": "python3"}
nb.metadata["language_info"] = {"name": "python", "version": "3.13.0"}
nbf.write(nb, "/home/yannis/Documents/Cours-3IL/Semestre 3/Analyse Numérique/Aide-memoire/Notebooks/03_Interpolation.ipynb")
print("Notebook 03 écrit :", len(C), "cellules")
