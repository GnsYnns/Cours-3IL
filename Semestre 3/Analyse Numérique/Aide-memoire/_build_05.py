# Régénère le notebook 05 — exécuter avec : ../.venv/bin/python _build_05.py
import nbformat as nbf

nb = nbf.v4.new_notebook()
C = []
md = lambda s: C.append(nbf.v4.new_markdown_cell(s))
code = lambda s: C.append(nbf.v4.new_code_cell(s))

md(r"""# Aide-mémoire 05 — Approximation (moindres carrés)

**Différence fondamentale avec l'interpolation :** l'approximation ne passe **pas exactement** par les points — elle minimise une erreur globale (robuste au bruit des mesures).

**Principe des moindres carrés :** données $(x_i, y_i)$, modèle $f(x, \beta)$ → chercher $\beta$ minimisant $S(\beta) = \sum_i \big(y_i - f(x_i, \beta)\big)^2$.

**Sommaire :**
1. Régression linéaire $f(x) = ax + b$
2. Évaluation : résidus, MSE, $R^2$
3. Moindres carrés polynomiaux (Jacobienne / Vandermonde)
4. Moindres carrés à base quelconque $\phi_k$ *(non vu)*
5. Linéarisation : modèles exponentiel et puissance *(non vu)*
6. Sur-apprentissage""")

code("""# Imports
import numpy as np
import matplotlib.pyplot as plt
import csv, os""")

md(r"""## 1. Régression linéaire

On cherche $f(x) = ax + b$ minimisant $\sum_i (y_i - ax_i - b)^2$. En annulant les dérivées partielles en $a$ et $b$ :
$$a = \frac{\sum_i (x_i - \bar{x})(y_i - \bar{y})}{\sum_i (x_i - \bar{x})^2}, \qquad b = \bar{y} - a\bar{x}$$
avec $\bar{x}, \bar{y}$ les moyennes.""")

code("""def regression_lineaire(x, y):
    x = np.asarray(x, dtype=float); y = np.asarray(y, dtype=float)
    a = np.sum((x - x.mean()) * (y - y.mean())) / np.sum((x - x.mean())**2)
    b = y.mean() - a * x.mean()
    return a, b

# Démonstration sur données bruitées : y = 1.27x + 0.89 + bruit
rng = np.random.default_rng(0)
x = np.linspace(0, 20, 200)
y = 1.27 * x + 0.89 + rng.uniform(-1.5, 1.5, len(x))
a, b = regression_lineaire(x, y)
print(f"a = {a:.4f} (attendu 1.27) | b = {b:.4f} (attendu 0.89)")
plt.scatter(x, y, s=10, alpha=0.6)
plt.plot(x, a * x + b, 'r', label=f'y = {a:.3f}x + {b:.3f}')
plt.legend(); plt.grid(True); plt.show()""")

md(r"""## 2. Évaluation de la qualité

- **Résidu** : $e_i = y_i - \hat{y}_i$ (à tracer en fonction de $x_i$ → doit être sans structure, centré sur 0)
- **MSE** (erreur quadratique moyenne) : $\frac{1}{n}\sum e_i^2$
- **Coefficient de détermination** : $R^2 = \dfrac{SCE}{SCT} = 1 - \dfrac{SRC}{SCT}$ avec
  - $SRC = \sum e_i^2$ (somme des carrés des résidus)
  - $SCT = \sum (y_i - \bar{y})^2$ (variation totale)
  - $SCE = \sum (\hat{y}_i - \bar{y})^2 = SCT - SRC$ (variance expliquée)

$R^2 \to 1$ : ajustement parfait ; $R^2 \to 0$ : pas de corrélation linéaire.""")

code("""def mse(y, y_pred):
    return np.mean((np.asarray(y) - np.asarray(y_pred))**2)

def coefficient_determination(y, y_pred):
    y = np.asarray(y, dtype=float); y_pred = np.asarray(y_pred)
    sct = np.sum((y - y.mean())**2)
    src = np.sum((y - y_pred)**2)
    return (sct - src) / sct

y_pred = a * x + b
residus = y - y_pred
print(f"MSE = {mse(y, y_pred):.4f} | R² = {coefficient_determination(y, y_pred):.4f}")
plt.scatter(x, residus, s=10, alpha=0.6); plt.axhline(0, color='r', ls='--')
plt.title('Résidus (doivent être centrés sur 0, sans structure)'); plt.grid(True); plt.show()""")

md(r"""## 3. Moindres carrés polynomiaux

Modèle $f(x) = \sum_{k=0}^{n} \beta_k x^k$ → système **linéaire** en $\beta$ : minimiser $\|J\beta - y\|^2$ où $J$ est la matrice de Vandermonde $J_{ik} = x_i^k$ ("Jacobienne" dans le vocabulaire du TP).

Solution des **équations normales** : $\beta = ({}^tJ\,J)^{-1}\,{}^tJ\,y$

> En pratique préférer `np.linalg.lstsq(J, y)` (numériquement plus stable que l'inversion de $J^TJ$).""")

code("""def matrice_jacobienne(x, n):
    '''Matrice de Vandermonde : J[i,k] = x_i^k, k = 0..n.'''
    x = np.asarray(x, dtype=float)
    J = np.zeros((len(x), n + 1))
    for k in range(n + 1):
        J[:, k] = x**k
    return J

def moindres_carres(x, y, n):
    '''Coefficients beta du polynôme de degré n approchant au mieux les données.'''
    J = matrice_jacobienne(x, n)
    y = np.asarray(y, dtype=float)
    return np.linalg.inv(J.T @ J) @ J.T @ y     # = np.linalg.lstsq(J, y, rcond=None)[0]

# Exemple TP05 : 5 points sur un polynôme de degré 3 exact
x_p = np.array([-2., -1., 0., 1., 2.]); y_p = np.array([-9., 0., 1., 0., 3.])
beta = moindres_carres(x_p, y_p, 3)
print("beta :", beta, "→ f(x) = x³ - x² - x + 1")
xg = np.linspace(-2, 2, 200)
plt.scatter(x_p, y_p, c='r', zorder=3)
plt.plot(xg, matrice_jacobienne(xg, 3) @ beta, label='n=3')
plt.legend(); plt.grid(True); plt.show()""")

md(r"""## 4. Moindres carrés à base de fonctions quelconques *(non vu)*

Le CM présente la forme générale $f(x,\beta) = \sum_k \beta_k\,\phi_k(x)$ — le TP n'a fait que le cas $\phi_k(x) = x^k$. Pour une base **arbitraire** (ex. $\{1, \sin x, \cos x\}$, $\{1, x, e^x\}$), il suffit de changer la construction de la Jacobienne : $J_{ik} = \phi_k(x_i)$. La solution reste $\beta = ({}^tJJ)^{-1}{}^tJ\,y$.""")

code("""def moindres_carres_base(x, y, phi_list):
    '''phi_list : liste de fonctions [phi_0, phi_1, ...]. J[i,k] = phi_k(x_i).'''
    x = np.asarray(x, dtype=float); y = np.asarray(y, dtype=float)
    J = np.column_stack([phi(x) for phi in phi_list])
    return np.linalg.lstsq(J, y, rcond=None)[0], J

# Exemple : données générées par f(x) = 2 + 1.5 sin(x) - cos(x)
x_g = np.linspace(0, 2*np.pi, 30)
y_g = 2 + 1.5*np.sin(x_g) - np.cos(x_g) + rng.normal(0, 0.05, 30)
phi = [np.ones_like, np.sin, np.cos]
beta_phi, J_phi = moindres_carres_base(x_g, y_g, phi)
print("beta :", beta_phi, "(attendu ≈ [2, 1.5, -1])")
plt.scatter(x_g, y_g, s=15, alpha=0.6)
xg = np.linspace(0, 2*np.pi, 200)
J_g = np.column_stack([p(xg) for p in phi])
plt.plot(xg, J_g @ beta_phi, 'r', label='fit')
plt.legend(); plt.grid(True); plt.show()""")

md(r"""## 5. Linéarisation : modèles non linéaires *(non vu)*

Astuce classique : certains modèles non linéaires se **linéarisent** par changement de variable, puis on applique la régression linéaire standard :

| Modèle | Transformation | Régression sur | Retour |
|---|---|---|---|
| $y = ae^{bx}$ | $\ln y = \ln a + bx$ | $(x_i, \ln y_i)$ | $a = e^{b_{reg}}$, $b = a_{reg}$ |
| $y = ax^b$ | $\ln y = \ln a + b\ln x$ | $(\ln x_i, \ln y_i)$ | $a = e^{b_{reg}}$, $b = a_{reg}$ |
| $y = \frac{x}{a+bx}$ | $\frac{1}{y} = a\cdot\frac{1}{x} + b$... | $(1/x_i, 1/y_i)$ | selon |""")

code("""# Exemple exponentiel : y = 2 e^{0.3x} + bruit
x_e = np.linspace(0, 5, 40)
y_e = 2 * np.exp(0.3 * x_e) * (1 + rng.normal(0, 0.05, 40))

a_reg, b_reg = regression_lineaire(x_e, np.log(y_e))   # ln y = ln a + b x
A_e, B_e = np.exp(b_reg), a_reg
print(f"y = {A_e:.3f} e^({B_e:.3f} x)  (attendu a=2, b=0.3)")
plt.scatter(x_e, y_e, s=15, alpha=0.6)
plt.plot(x_e, A_e * np.exp(B_e * x_e), 'r'); plt.grid(True); plt.show()""")

md(r"""## 6. Sur-apprentissage

Augmenter le degré $n$ diminue toujours la SRC (jusqu'à 0 quand $n \ge$ nb points $- 1$ : le modèle **interpole**). Sur données bruitées, le polynôme épouse le bruit → mauvaise généralisation. Choisir le plus petit $n$ qui capture la tendance.""")

code("""# Données bruitées y = sin : SRC vs degré
x_b = np.linspace(0, 2*np.pi, 15); y_b = np.sin(x_b) + rng.normal(0, 0.2, 15)
src = [np.sum((y_b - matrice_jacobienne(x_b, n) @ moindres_carres(x_b, y_b, n))**2) for n in range(1, 10)]
plt.plot(range(1, 10), src, 'o-'); plt.xlabel('degré n'); plt.ylabel('SRC'); plt.grid(True)
plt.title('La SRC décroît toujours : attention au sur-apprentissage'); plt.show()""")

md(r"""## Récapitulatif

| Notion | Formule | Rôle |
|---|---|---|
| Régression linéaire | $a = \frac{\sum (x_i-\bar x)(y_i-\bar y)}{\sum (x_i-\bar x)^2}$, $b = \bar y - a\bar x$ | droite des moindres carrés |
| Résidu | $e_i = y_i - \hat y_i$ | diagnostic local |
| MSE | $\frac1n \sum e_i^2$ | erreur globale |
| $R^2$ | $1 - SRC/SCT$ | qualité d'ajustement ($\to 1$ = bon) |
| Moindres carrés poly. | $\beta = ({}^tJJ)^{-1}{}^tJy$ | modèle polynomial quelconque |
| Base quelconque | $J_{ik} = \phi_k(x_i)$ | toute famille de fonctions |
| Linéarisation | $\ln y = \ln a + bx$ etc. | modèles $ae^{bx}$, $ax^b$ |

**Réflexes :** interpolation ≠ approximation (le polynôme ne passe pas par les points) ; toujours regarder les résidus ; `np.linalg.lstsq` si $J^TJ$ mal conditionné.""")

nb.cells = C
nb.metadata["kernelspec"] = {"display_name": "Python 3 (ipykernel)", "language": "python", "name": "python3"}
nb.metadata["language_info"] = {"name": "python", "version": "3.13.0"}
nbf.write(nb, "/home/yannis/Documents/Cours-3IL/Semestre 3/Analyse Numérique/Aide-memoire/Notebooks/05_Approximation.ipynb")
print("Notebook 05 écrit :", len(C), "cellules")
