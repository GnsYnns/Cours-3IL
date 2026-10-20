# Régénère le notebook 04 — exécuter avec : ../.venv/bin/python _build_04.py
import nbformat as nbf

nb = nbf.v4.new_notebook()
C = []
md = lambda s: C.append(nbf.v4.new_markdown_cell(s))
code = lambda s: C.append(nbf.v4.new_code_cell(s))

md(r"""# Aide-mémoire 04 — Intégration numérique

**Problème :** approcher $\displaystyle I = \int_a^b f(x)\,\mathrm{d}x$ quand la primitive est inconnue ou $f$ n'est connue qu'en des points.

**Idée générale (Newton-Cotes) :** découper $[a,b]$ en $n$ sous-intervalles, remplacer $f$ par un polynôme d'interpolation sur chacun, sommer. Toutes ces méthodes ont la signature `methode(f, a, b, n)`.

**Sommaire :**
1. Rectangles (gauche, droit, milieu)
2. Trapèzes
3. Simpson
4. Trapèzes corrigés (annale 2024)
5. Newton-Cotes généralisé : Simpson 3/8, Boole *(non vu)*
6. Gauss-Legendre *(non vu)*
7. Romberg *(non vu)*
8. Monte-Carlo *(non vu)*
9. Comparaisons d'ordre et d'erreur""")

code("""# Imports
import numpy as np
import matplotlib.pyplot as plt
import scipy.integrate""")

md(r"""## 1. Méthode des rectangles

Sur chaque $[x_i, x_{i+1}]$ ($h = \frac{b-a}{n}$), on remplace $f$ par une constante :
- **gauche** : $h\,f(x_i)$  •  **droit** : $h\,f(x_{i+1})$  •  **milieu** : $h\,f\!\left(\frac{x_i+x_{i+1}}{2}\right)$

Ordre : $O(h)$ pour gauche/droit, $O(h^2)$ pour le milieu.""")

code("""def rectangles_gauche(f, a, b, n):
    h = (b - a) / n
    return h * sum(f(a + i * h) for i in range(n))

def rectangles_droit(f, a, b, n):
    h = (b - a) / n
    return h * sum(f(a + i * h) for i in range(1, n + 1))

def rectangles_milieu(f, a, b, n):
    h = (b - a) / n
    return h * sum(f(a + (i + 0.5) * h) for i in range(n))""")

md(r"""## 2. Méthode des trapèzes

On remplace $f$ par le segment de droite entre les deux bornes (interpolation de degré 1) :
$$\int_{x_i}^{x_{i+1}} f \approx \frac{h}{2}\big(f(x_i) + f(x_{i+1})\big) \;\Rightarrow\; I \approx h\left[\frac{f(a)+f(b)}{2} + \sum_{i=1}^{n-1} f(x_i)\right]$$
Erreur en $O(h^2)$.""")

code("""def trapezes(f, a, b, n):
    h = (b - a) / n
    return h * ((f(a) + f(b)) / 2 + sum(f(a + i * h) for i in range(1, n)))""")

md(r"""## 3. Méthode de Simpson

On remplace $f$ par une **parabole** (interpolation de degré 2) sur chaque paire d'intervalles — $n$ doit être **pair** :
$$I \approx \frac{h}{3}\left[f(a) + f(b) + 4\sum_{i\ \mathrm{impair}} f(x_i) + 2\sum_{i\ \mathrm{pair}} f(x_i)\right]$$
Erreur en $O(h^4)$ : exacte pour les polynômes de degré $\le 3$ (degré d'exactitude 3).""")

code("""def simpson(f, a, b, n):
    if n % 2 != 0:
        raise ValueError("n doit être pair pour Simpson")
    h = (b - a) / n
    s = f(a) + f(b)
    s += 4 * sum(f(a + i * h) for i in range(1, n, 2))
    s += 2 * sum(f(a + i * h) for i in range(2, n, 2))
    return h * s / 3""")

md(r"""## 4. Trapèzes corrigés (annale 2024)

Comme les trapèzes mais on impose aussi les **dérivées** aux bornes (polynôme de degré 3 type Hermite) :
$$\int_{x_{i-1}}^{x_i} f \approx \frac{h_i}{2}\big(f(x_i)+f(x_{i-1})\big) + \frac{h_i^2}{12}\big(f'(x_{i-1}) - f'(x_i)\big)$$
Nécessite de connaître $f'$. Signature : `trapezes_corriges(f, df, a, b, n)`.

> **Réflexe exam :** quand l'énoncé donne la formule sur **un** sous-intervalle $[x_{i-1}, x_i]$, écrire une boucle qui somme les contributions — c'est exactement la correction 2024.""")

code("""def trapezes_corriges(f, df, a, b, n):
    res = 0
    points = np.linspace(a, b, n)
    for i in range(1, n):
        h = points[i] - points[i-1]
        res += h / 2 * (f(points[i]) + f(points[i-1])) + h**2 / 12 * (df(points[i-1]) - df(points[i]))
    return res""")

md(r"""## 5. Newton-Cotes généralisé *(non vu)*

Même famille que trapèzes/Simpson : interpoler $f$ par un polynôme de degré $d$ sur des points équirépartis → poids fixes. Si l'énoncé donne un tableau de poids, il suffit de les sommer :

| Nom | degré | Formule sur un paquet de sous-intervalles | Degré exactitude |
|---|---|---|---|
| Trapèzes | 1 | $\frac{h}{2}[f_0 + f_1]$ | 1 |
| Simpson | 2 | $\frac{h}{3}[f_0 + 4f_1 + f_2]$ | 3 |
| Simpson 3/8 | 3 | $\frac{3h}{8}[f_0 + 3f_1 + 3f_2 + f_3]$ | 3 |
| Boole | 4 | $\frac{2h}{45}[7f_0 + 32f_1 + 12f_2 + 32f_3 + 7f_4]$ | 5 |

($h$ = pas entre deux points consécutifs ; $f_i = f(x_i)$.)""")

code("""def simpson_3_8(f, a, b, n):
    '''n doit être un multiple de 3.'''
    if n % 3 != 0:
        raise ValueError("n multiple de 3 requis")
    h = (b - a) / n
    s = f(a) + f(b)
    for i in range(1, n):
        s += (2 if i % 3 == 0 else 3) * f(a + i * h)
    return 3 * h * s / 8

def boole(f, a, b, n):
    '''n doit être un multiple de 4.'''
    if n % 4 != 0:
        raise ValueError("n multiple de 4 requis")
    h = (b - a) / n
    poids = [7, 32, 12, 32, 7]
    s = 0
    for k in range(0, n, 4):
        for j, w in enumerate(poids):
            s += w * f(a + (k + j) * h)
    return 2 * h * s / 45""")

md(r"""## 6. Quadrature de Gauss-Legendre *(non vu)*

Idée : choisir **les points ET les poids** pour maximiser le degré d'exactitude. À 2 points sur $[-1,1]$ (après changement de variable $x = \frac{b-a}{2}t + \frac{a+b}{2}$) :
$$\int_a^b f \approx \frac{b-a}{2}\left[f\!\left(\tfrac{a+b}{2} - \tfrac{b-a}{2\sqrt 3}\right) + f\!\left(\tfrac{a+b}{2} + \tfrac{b-a}{2\sqrt 3}\right)\right]$$
Degré d'exactitude 3 avec seulement 2 évaluations !""")

code("""def gauss_legendre2(f, a, b):
    t = 1 / np.sqrt(3)
    m = (a + b) / 2; h = (b - a) / 2
    return h * (f(m - h * t) + f(m + h * t))

def gauss_legendre_n(f, a, b, n):
    '''n points de Gauss-Legendre via numpy (points t_i et poids w_i sur [-1,1]).'''
    t, w = np.polynomial.legendre.leggauss(n)
    m = (a + b) / 2; h = (b - a) / 2
    return h * np.sum(w * np.array([f(m + h * ti) for ti in t]))""")

md(r"""## 7. Extrapolation de Romberg *(non vu)*

On calcule les trapèzes $T(h), T(h/2), T(h/4), \dots$ puis on extrapole pour éliminer les termes d'erreur :
$$R_{i,j} = \frac{4^j R_{i,j-1} - R_{i-1,j-1}}{4^j - 1}$$""")

code("""def romberg(f, a, b, nb_etages):
    R = [[0.0] * (nb_etages + 1) for _ in range(nb_etages + 1)]
    for i in range(nb_etages + 1):
        R[i][0] = trapezes(f, a, b, 2**i)
        for j in range(1, i + 1):
            R[i][j] = (4**j * R[i][j-1] - R[i-1][j-1]) / (4**j - 1)
    return R[nb_etages][nb_etages]""")

md(r"""## 8. Méthode de Monte-Carlo *(non vu)*

Approche **probabiliste** radicalement différente : tirer $N$ points uniformément dans $[a,b]$, moyenner les valeurs de $f$ :
$$I \approx (b - a)\cdot\frac{1}{N}\sum_{i=1}^{N} f(x_i), \qquad x_i \sim \mathcal{U}[a,b]$$
L'erreur décroît en $O(1/\sqrt{N})$ — lent en 1D, mais c'est la méthode qui **survit en grande dimension**.""")

code("""def monte_carlo(f, a, b, N, graine=0):
    rng = np.random.default_rng(graine)
    x = rng.uniform(a, b, N)
    return (b - a) * np.mean([f(xi) for xi in x])""")

md(r"""## 9. Comparaisons

Test sur $\displaystyle \int_0^2 (3x^2+4)\,\mathrm{d}x = \left[x^3 + 4x\right]_0^2 = 16$ (l'exemple de l'annale 2024), puis courbe erreur vs $n$ — le type de question qui revient chaque année.""")

code("""f = lambda x: 3 * x**2 + 4
df = lambda x: 6 * x
I_exact = 16.0
n = 1000

print("rect. gauche :", rectangles_gauche(f, 0, 2, n))
print("rect. milieu :", rectangles_milieu(f, 0, 2, n))
print("trapèzes     :", trapezes(f, 0, 2, n))
print("Simpson      :", simpson(f, 0, 2, n))
print("trap. corrigés:", trapezes_corriges(f, df, 0, 2, n))
print("Simpson 3/8  :", simpson_3_8(f, 0, 2, 999))
print("Boole        :", boole(f, 0, 2, 1000))
print("Gauss-Leg. 2 :", gauss_legendre2(f, 0, 2))
print("Gauss-Leg. 4 :", gauss_legendre_n(f, 0, 2, 4))
print("Romberg      :", romberg(f, 0, 2, 8))
print("Monte-Carlo  :", monte_carlo(f, 0, 2, 100000))
print("scipy.quad   :", scipy.integrate.quad(f, 0, 2))""")

code("""# Courbe d'erreur en fonction de n (échelle log-log : pente = ordre de la méthode)
ns = np.array([4, 8, 16, 32, 64, 128, 256, 512])
methodes = {
    "rect. gauche": rectangles_gauche,
    "rect. milieu": rectangles_milieu,
    "trapèzes": trapezes,
    "Simpson": simpson,
    "trap. corrigés": lambda f_, a_, b_, n_: trapezes_corriges(f_, df, a_, b_, n_),
}
for nom, m in methodes.items():
    erreurs = [abs(m(f, 0, 2, int(k)) - I_exact) for k in ns]
    plt.loglog(ns, erreurs, 'o-', label=nom)
plt.xlabel('n'); plt.ylabel('erreur'); plt.legend(); plt.grid(True)
plt.title("Erreur vs n (log-log) : la pente donne l'ordre")
plt.show()""")

md(r"""## Récapitulatif

| Méthode | Interpolation | Degré d'exactitude | Ordre erreur | Besoin |
|---|---|---|---|---|
| Rect. gauche/droit | constante | 0 | $O(h)$ | $f$ |
| Rect. milieu | constante | 1 | $O(h^2)$ | $f$ |
| Trapèzes | droite (deg. 1) | 1 | $O(h^2)$ | $f$ |
| Simpson | parabole (deg. 2) | 3 | $O(h^4)$ | $f$, $n$ pair |
| Simpson 3/8 | cubique (deg. 3) | 3 | $O(h^4)$ | $f$, $n$ mult. de 3 |
| Boole | deg. 4 | 5 | $O(h^6)$ | $f$, $n$ mult. de 4 |
| Trapèzes corrigés | Hermite (deg. 3) | 3 | $O(h^4)$ | $f$ **et $f'$** |
| Gauss-Legendre n pts | — | $2n-1$ | — | $f$, n évaluations |
| Romberg | extrapolation | croît | très rapide | $f$ |
| Monte-Carlo | — | — | $O(1/\sqrt N)$ | $f$, tirage aléatoire |

**Réflexes :** $h = (b-a)/n$ ; penser au cas où l'énoncé compte les **points** ($n+1$ points = $n$ intervalles, `np.linspace(a,b,n)` vs `n+1` — lire l'énoncé !) ; vérifier avec `scipy.integrate.quad` ; erreur = `abs(I_exact - I_approchée)`.""")

nb.cells = C
nb.metadata["kernelspec"] = {"display_name": "Python 3 (ipykernel)", "language": "python", "name": "python3"}
nb.metadata["language_info"] = {"name": "python", "version": "3.13.0"}
nbf.write(nb, "/home/yannis/Documents/Cours-3IL/Semestre 3/Analyse Numérique/Aide-memoire/Notebooks/04_Integration.ipynb")
print("Notebook 04 écrit :", len(C), "cellules")
