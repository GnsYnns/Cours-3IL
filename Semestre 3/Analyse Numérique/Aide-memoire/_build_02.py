# Régénère le notebook 02 — exécuter avec : ../.venv/bin/python _build_02.py
import nbformat as nbf

nb = nbf.v4.new_notebook()
C = []
md = lambda s: C.append(nbf.v4.new_markdown_cell(s))
code = lambda s: C.append(nbf.v4.new_code_cell(s))

md(r"""# Aide-mémoire 02 — Résolution d'équations non linéaires

**Problème :** trouver $x$ tel que $f(x) = 0$ ("recherche de zéro"). En pratique on se ramène toujours à cette forme : $g(x) = h(x) \iff f(x) = g(x) - h(x) = 0$.

**Étape 0 obligatoire :** tracer la fonction pour identifier le nombre de zéros et un **intervalle de recherche** par zéro. Justifier l'existence par le **TVI** : $f$ continue sur $[a,b]$ et $f(a)\cdot f(b) < 0$ $\Rightarrow$ au moins un zéro dans $]a,b[$.

**Sommaire :**
1. Dichotomie
2. Regula falsi (fausse position) *(non vu)*
3. Sécante
4. Newton
5. Point fixe (+ accélération de Steffensen *(non vu)*)
6. Newton multidimensionnel *(non vu)*
7. Références scipy et comparaisons""")

code("""# Imports
import math
import numpy as np
import matplotlib.pyplot as plt
import scipy.optimize""")

md(r"""## 0. Fonctions de test et cadrage

On reprend les trois fonctions du TP03 :
- $f_1(x) = x^2 - 2$ → zéros en $\pm\sqrt{2}$
- $f_2(x) = x - e^{-x}$ → zéro $\approx 0{,}567$ (constante Oméga)
- $f_3(x) = \sqrt{x} - 0{,}5$ → zéro en $0{,}25$""")

code("""f1 = lambda x: x**2 - 2
f2 = lambda x: x - math.exp(-x)
f3 = lambda x: math.sqrt(x) - 0.5

df1 = lambda x: 2*x
df2 = lambda x: 1 + math.exp(-x)
df3 = lambda x: 1 / (2*math.sqrt(x))

x = np.linspace(-2, 2, 400)
xp = np.linspace(0, 2, 400)
plt.plot(x, [f1(t) for t in x], label='f1')
plt.plot(x, [f2(t) for t in x], label='f2')
plt.plot(xp, [f3(t) for t in xp], label='f3')
plt.axhline(0, color='black', lw=0.8); plt.grid(True); plt.legend(); plt.show()""")

md(r"""## 1. Dichotomie

**Principe :** sur $[a,b]$ avec $f(a)f(b)<0$, on coupe l'intervalle en deux à chaque itération en gardant la moitié où le signe change. **Toujours convergente**, mais lente (erreur divisée par 2 à chaque pas : convergence linéaire, $\frac{b-a}{2^k}$).

**Pièges :** vérifier $f(a)f(b)<0$ au départ ; attention au critère d'arrêt choisi par l'énoncé ($|f(m)|<\epsilon$ ou $(b-a)/2<\epsilon$ ou $|x_{k+1}-x_k|<\epsilon$).""")

code("""def dichotomie(f, a, b, epsilon):
    '''Zéro de f sur [a,b]. Critère : |f(m)| < epsilon.'''
    if f(a) * f(b) > 0:
        raise ValueError("f(a) et f(b) doivent être de signes opposés")
    k = 0
    m = (a + b) / 2
    while abs(f(m)) > epsilon:
        if f(m) * f(a) < 0:
            b = m
        else:
            a = m
        m = (a + b) / 2
        k += 1
    return m, k

print(dichotomie(f1, 0, 2, 1e-10), "exact :", math.sqrt(2))
print(dichotomie(f2, 0, 1, 1e-10), "ref : 0.567143290410")
print(dichotomie(f3, 0, 1, 1e-10), "exact : 0.25")""")

md(r"""## 2. Regula falsi / fausse position *(non vu)*

Variante de la dichotomie : au lieu du milieu, on prend l'**intersection de la corde** $[(a,f(a)),(b,f(b))]$ avec l'axe des abscisses :
$$c = b - f(b)\,\frac{b - a}{f(b) - f(a)}$$
On garde le sous-intervalle où le signe change. Conserve la garantie de convergence de la dichotomie, souvent plus rapide.""")

code("""def regula_falsi(f, a, b, epsilon):
    if f(a) * f(b) > 0:
        raise ValueError("f(a) et f(b) doivent être de signes opposés")
    k = 0
    c = b - f(b) * (b - a) / (f(b) - f(a))
    while abs(f(c)) > epsilon:
        if f(c) * f(a) < 0:
            b = c
        else:
            a = c
        c = b - f(b) * (b - a) / (f(b) - f(a))
        k += 1
    return c, k

print(regula_falsi(f1, 0, 2, 1e-10))""")

md(r"""## 3. Méthode de la sécante

Comme Newton mais **sans dérivée** : on approche $f'(x_n)$ par le taux d'accroissement des deux derniers points :
$$x_{n+1} = x_n - f(x_n)\,\frac{x_n - x_{n-1}}{f(x_n) - f(x_{n-1})}$$
Ordre $\approx 1{,}618$ (nombre d'or). Nécessite **deux** points de départ, pas de condition de signe.""")

code("""def secante(f, x0, x1, epsilon, max_iter=100):
    k = 0
    while abs(x1 - x0) >= epsilon and k < max_iter:
        x0, x1 = x1, x1 - f(x1) * (x1 - x0) / (f(x1) - f(x0))
        k += 1
    return x1, k

print(secante(f1, 1, 2, 1e-10), "exact :", math.sqrt(2))
print(secante(f2, 0, 1, 1e-10))""")

md(r"""## 4. Méthode de Newton

**Principe :** itération de la tangente : $x_{n+1} = x_n - \dfrac{f(x_n)}{f'(x_n)}$. Convergence **quadratique** (ordre 2) au voisinage d'un zéro simple — très rapide.

**Pièges :** nécessite $f'$ ; échoue si $f'(x_n) = 0$ ou si $x_0$ est trop loin (divergence, cycles). Vérifier avec `scipy.optimize.newton(f, x0, fprime=df)`.""")

code("""def newton(f, df, x0, epsilon, max_iter=100):
    x = x0
    k = 0
    while abs(f(x)) > epsilon and k < max_iter:
        if df(x) == 0:
            raise ValueError("Dérivée nulle : Newton impossible")
        x = x - f(x) / df(x)
        k += 1
    if k == max_iter and abs(f(x)) > epsilon:
        raise RuntimeError("Pas de convergence")
    return x, k

print(newton(f1, df1, 1.5, 1e-10), "exact :", math.sqrt(2))
print("scipy   :", scipy.optimize.newton(f1, 1.5, fprime=df1, tol=1e-10))
print(newton(f2, df2, 0.5, 1e-10), "ref : 0.567143290410")""")

md(r"""## 5. Méthode du point fixe

**Principe :** réécrire $f(x)=0$ sous la forme $x = g(x)$ et itérer $x_{n+1} = g(x_n)$.

**Condition de convergence :** $g$ **contractante** au voisinage du point fixe, c.-à-d. $|g'(x)| < 1$ — à vérifier **avant** d'appliquer. Le choix de $g$ n'est pas unique et détermine tout (convergence, vitesse, quel zéro est atteint).

Choix classiques : isoler $x$ dans l'équation ; relaxation $g(x) = x - \lambda f(x)$ avec $\lambda$ tel que $|1 - \lambda f'(x^*)| < 1$ ; la méthode de Newton est un point fixe avec $g(x) = x - f(x)/f'(x)$.""")

code("""def point_fixe(g, x0, epsilon, max_iter=1000):
    x = x0
    for k in range(1, max_iter + 1):
        x_new = g(x)
        if not np.isfinite(x_new):
            raise RuntimeError("Divergence (valeur non finie)")
        if abs(x_new - x) < epsilon:
            return x_new, k
        x = x_new
    raise RuntimeError("Pas de convergence")

# g(x) = e^{-x} pour f2 : |g'(x)| = e^{-x} < 1 au voisinage de 0.567
g2 = lambda x: math.exp(-x)
print(point_fixe(g2, 0.5, 1e-10), "| g'(x*)| =", abs(-math.exp(-0.567143290410)))""")

md(r"""### 5 bis. Accélération d'Aitken / Steffensen *(non vu)*

Pour accélérer une suite à convergence **linéaire** (point fixe, dichotomie), l'**accélération d'Aitken $\Delta^2$** extrapole :
$$\hat{x}_n = x_n - \frac{(x_{n+1} - x_n)^2}{x_{n+2} - 2x_{n+1} + x_n}$$
La **méthode de Steffensen** applique cette extrapolation tous les 3 itérés du point fixe → convergence quadratique sans dérivée.""")

code("""def steffensen(g, x0, epsilon, max_iter=100):
    x = x0
    for k in range(1, max_iter + 1):
        x1 = g(x); x2 = g(x1)
        denom = x2 - 2 * x1 + x
        if abs(denom) < 1e-18:
            return x2, k
        x_new = x - (x1 - x)**2 / denom      # extrapolation d'Aitken
        if abs(x_new - x) < epsilon:
            return x_new, k
        x = x_new
    raise RuntimeError("Pas de convergence")

print("Steffensen :", steffensen(g2, 0.5, 1e-10), "| point fixe :", point_fixe(g2, 0.5, 1e-10))""")

md(r"""## 6. Newton multidimensionnel *(non vu)*

Pour un **système** non linéaire $F(X) = 0$ avec $F : \mathbb{R}^n \to \mathbb{R}^n$ :
$$X_{k+1} = X_k - J_F(X_k)^{-1}F(X_k)$$
$J_F$ = jacobienne ($J_{ij} = \partial F_i/\partial x_j$). En pratique on ne calcule pas l'inverse : on **résout le système linéaire** $J_F(X_k)\,\Delta = F(X_k)$ puis $X_{k+1} = X_k - \Delta$ — joli lien avec le notebook 01 !""")

code("""def newton_nd(F, JF, X0, epsilon, max_iter=100):
    X = np.asarray(X0, dtype=float)
    for k in range(1, max_iter + 1):
        delta = np.linalg.solve(JF(X), F(X))   # J Δ = F(X)
        X = X - delta
        if np.linalg.norm(delta) < epsilon:
            return X, k
    raise RuntimeError("Pas de convergence")

# Exemple : x² + y² = 2 et x·y = 1 → solutions (±1, ±1)
F = lambda X: np.array([X[0]**2 + X[1]**2 - 2, X[0] * X[1] - 1])
JF = lambda X: np.array([[2*X[0], 2*X[1]], [X[1], X[0]]])
sol_nd = newton_nd(F, JF, [1.5, 0.5], 1e-10)
print("Newton nD :", sol_nd)
print("fsolve    :", scipy.optimize.fsolve(F, [1.5, 0.5]))""")

md(r"""## 7. Références scipy (vérifications)

- `scipy.optimize.brentq(f, a, b)` : méthode de Brent (dichotomie + sécante + interpolation inverse) — la plus robuste sur intervalle.
- `scipy.optimize.newton(f, x0, fprime=df)` : Newton/sécante.
- `scipy.optimize.fsolve(F, X0)` : systèmes non linéaires.
- `np.roots([coeffs])` : toutes les racines d'un **polynôme** (coeffs par degré décroissant).""")

code("""print("brentq f1 :", scipy.optimize.brentq(f1, 0, 2))
print("np.roots x²-2 :", np.roots([1, 0, -2]))""")

md(r"""## 8. Tableau comparatif

| Méthode | Données requises | Convergence | Garantie |
|---|---|---|---|
| Dichotomie | $[a,b]$ avec $f(a)f(b)<0$ | linéaire (÷2 par pas) | toujours |
| Regula falsi | idem | linéaire à superlinéaire | toujours (signe) |
| Sécante | 2 points $x_0,x_1$ | ordre $\approx 1{,}62$ | locale |
| Newton | $x_0$, $f'$ | quadratique (ordre 2) | locale, échoue si $f'=0$ |
| Point fixe | $x_0$, $g$ avec $\|g'\|<1$ | linéaire (sauf si $g'=0$) | locale, sensible au choix de $g$ |
| Steffensen | $x_0$, $g$ | quadratique | locale, pas de dérivée |
| Newton nD | $X_0$, jacobienne $J_F$ | quadratique | locale ; résout un système par pas |

**Réflexes :** tracer $f$ d'abord ; justifier l'existence par le TVI ; vérifier avec `scipy.optimize.newton` ; compter les itérations pour comparer les vitesses.""")

nb.cells = C
nb.metadata["kernelspec"] = {"display_name": "Python 3 (ipykernel)", "language": "python", "name": "python3"}
nb.metadata["language_info"] = {"name": "python", "version": "3.13.0"}
nbf.write(nb, "/home/yannis/Documents/Cours-3IL/Semestre 3/Analyse Numérique/Aide-memoire/Notebooks/02_Equations_non_lineaires.ipynb")
print("Notebook 02 écrit :", len(C), "cellules")
