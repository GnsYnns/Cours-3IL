# Régénère le notebook 06 — exécuter avec : ../.venv/bin/python _build_06.py
import nbformat as nbf

nb = nbf.v4.new_notebook()
C = []
md = lambda s: C.append(nbf.v4.new_markdown_cell(s))
code = lambda s: C.append(nbf.v4.new_code_cell(s))

md(r"""# Aide-mémoire 06 — Équations différentielles ordinaires (EDO)

*Chapitre non vu en cours — inclus car le contrôle introduit des méthodes nouvelles (l'intégration est tombée en 2024 sans être au programme).*

**Problème de Cauchy :** $y'(t) = f(t, y(t))$ avec $y(t_0) = y_0$. On approche $y$ aux instants $t_i = t_0 + i\,h$, pas $h = \frac{t_f - t_0}{n}$.

**Sommaire :**
1. Euler explicite
2. Euler implicite *(non vu)*
3. Euler modifié / méthode du point milieu
4. Heun (trapèzes)
5. Runge-Kutta d'ordre 4 (RK4)
6. Adams-Bashforth (schéma multi-pas) *(non vu)*
7. Comparaison des ordres""")

code("""# Imports
import numpy as np
import matplotlib.pyplot as plt
import scipy.integrate""")

md(r"""## 1. Euler explicite

Idée : $y(t+h) \approx y(t) + h\,y'(t)$. Schéma :
$$y_{i+1} = y_i + h\,f(t_i, y_i)$$
Ordre 1 : erreur globale en $O(h)$. Signature : `euler(f, t0, y0, tf, n)` → renvoie `(t, y)` tableaux.""")

code("""def euler(f, t0, y0, tf, n):
    h = (tf - t0) / n
    t = np.linspace(t0, tf, n + 1)
    y = np.zeros(n + 1); y[0] = y0
    for i in range(n):
        y[i+1] = y[i] + h * f(t[i], y[i])
    return t, y""")

md(r"""## 2. Euler implicite *(non vu)*

Le schéma utilise la pente **en fin de pas** : $y_{i+1} = y_i + h\,f(t_{i+1}, y_{i+1})$ — $y_{i+1}$ apparaît des deux côtés → **équation à résoudre à chaque pas**, typiquement par point fixe interne ($z_{k+1} = y_i + h\,f(t_{i+1}, z_k)$) ou Newton. Coûteux mais beaucoup plus **stable** (indispensable pour les équations raides).""")

code("""def euler_implicite(f, t0, y0, tf, n, tol=1e-10):
    h = (tf - t0) / n
    t = np.linspace(t0, tf, n + 1)
    y = np.zeros(n + 1); y[0] = y0
    for i in range(n):
        z = y[i]                                  # amorçage
        for _ in range(100):                      # point fixe interne : z = y_i + h f(t_{i+1}, z)
            z_new = y[i] + h * f(t[i+1], z)
            if abs(z_new - z) < tol:
                z = z_new; break
            z = z_new
        y[i+1] = z
    return t, y""")

md(r"""## 3. Euler modifié / point milieu (ordre 2)

On évalue la pente au **milieu** du pas :
$$y_{i+1} = y_i + h\,f\!\left(t_i + \frac{h}{2},\; y_i + \frac{h}{2}f(t_i, y_i)\right)$$""")

code("""def point_milieu(f, t0, y0, tf, n):
    h = (tf - t0) / n
    t = np.linspace(t0, tf, n + 1)
    y = np.zeros(n + 1); y[0] = y0
    for i in range(n):
        k1 = f(t[i], y[i])
        y[i+1] = y[i] + h * f(t[i] + h/2, y[i] + h/2 * k1)
    return t, y""")

md(r"""## 4. Méthode de Heun / trapèzes (ordre 2)

Moyenne de la pente en début et en fin de pas (prédicteur Euler + correcteur) :
$$y_{i+1} = y_i + \frac{h}{2}\big[f(t_i, y_i) + f(t_{i+1},\, y_i + h\,f(t_i,y_i))\big]$$""")

code("""def heun(f, t0, y0, tf, n):
    h = (tf - t0) / n
    t = np.linspace(t0, tf, n + 1)
    y = np.zeros(n + 1); y[0] = y0
    for i in range(n):
        k1 = f(t[i], y[i])
        k2 = f(t[i+1], y[i] + h * k1)
        y[i+1] = y[i] + h / 2 * (k1 + k2)
    return t, y""")

md(r"""## 5. Runge-Kutta d'ordre 4 (RK4)

La référence : moyenne pondérée de 4 évaluations de pente. Erreur en $O(h^4)$.
$$\begin{aligned}
k_1 &= f(t_i, y_i) & k_2 &= f(t_i + h/2,\; y_i + h\,k_1/2)\\
k_3 &= f(t_i + h/2,\; y_i + h\,k_2/2) & k_4 &= f(t_i + h,\; y_i + h\,k_3)
\end{aligned}$$
$$y_{i+1} = y_i + \frac{h}{6}(k_1 + 2k_2 + 2k_3 + k_4)$$""")

code("""def rk4(f, t0, y0, tf, n):
    h = (tf - t0) / n
    t = np.linspace(t0, tf, n + 1)
    y = np.zeros(n + 1); y[0] = y0
    for i in range(n):
        k1 = f(t[i], y[i])
        k2 = f(t[i] + h/2, y[i] + h/2 * k1)
        k3 = f(t[i] + h/2, y[i] + h/2 * k2)
        k4 = f(t[i] + h,   y[i] + h * k3)
        y[i+1] = y[i] + h / 6 * (k1 + 2*k2 + 2*k3 + k4)
    return t, y""")

md(r"""## 6. Adams-Bashforth — schéma multi-pas *(non vu)*

Les schémas précédents sont **à un pas** (n'utilisent que $y_i$). Les méthodes **multi-pas** réutilisent les pentes des pas précédents pour augmenter l'ordre sans évaluations supplémentaires. Adams-Bashforth d'ordre 2 :
$$y_{i+1} = y_i + \frac{h}{2}\big(3f(t_i, y_i) - f(t_{i-1}, y_{i-1})\big)$$
**Piège :** le premier pas ne peut pas être calculé (pas de $f_{-1}$) → il faut l'**amorcer** avec un schéma à un pas (Euler ou RK4).""")

code("""def adams_bashforth2(f, t0, y0, tf, n):
    h = (tf - t0) / n
    t = np.linspace(t0, tf, n + 1)
    y = np.zeros(n + 1); y[0] = y0
    y[1] = y[0] + h * f(t[0], y[0])               # amorçage : 1 pas d'Euler
    for i in range(1, n):
        y[i+1] = y[i] + h / 2 * (3 * f(t[i], y[i]) - f(t[i-1], y[i-1]))
    return t, y""")

md(r"""## 7. Comparaison sur un exemple

$y' = y$ avec $y(0) = 1$ → solution exacte $y = e^t$ sur $[0, 2]$. Comparaison visuelle puis erreur en $t_f$ vs $h$ (log-log : la pente donne l'ordre).""")

code("""f = lambda t, y: y
exacte = lambda t: np.exp(t)

t_e, y_e = euler(f, 0, 1, 2, 20)
t_i, y_i = euler_implicite(f, 0, 1, 2, 20)
t_m, y_m = point_milieu(f, 0, 1, 2, 20)
t_h, y_h = heun(f, 0, 1, 2, 20)
t_r, y_r = rk4(f, 0, 1, 2, 20)
t_a, y_a = adams_bashforth2(f, 0, 1, 2, 20)

t_fine = np.linspace(0, 2, 200)
plt.plot(t_fine, exacte(t_fine), 'k', lw=2, label='exacte e^t')
plt.plot(t_e, y_e, 'o-', ms=3, label='Euler')
plt.plot(t_i, y_i, 'v-', ms=3, label='Euler implicite')
plt.plot(t_m, y_m, 's-', ms=3, label='point milieu')
plt.plot(t_h, y_h, '^-', ms=3, label='Heun')
plt.plot(t_r, y_r, 'd-', ms=3, label='RK4')
plt.plot(t_a, y_a, 'x-', ms=4, label='Adams-Bashforth 2')
plt.legend(); plt.grid(True); plt.show()

sol = scipy.integrate.solve_ivp(f, (0, 2), [1.], t_eval=[2.])
print("solve_ivp en t=2 :", sol.y[0][-1], "| exact :", np.exp(2))""")

code("""ns = np.array([10, 20, 40, 80, 160, 320])
for nom, m in [("Euler", euler), ("Euler implicite", euler_implicite), ("point milieu", point_milieu), ("Heun", heun), ("Adams-Bashforth", adams_bashforth2), ("RK4", rk4)]:
    errs = [abs(m(f, 0, 1, 2, n)[1][-1] - np.exp(2)) for n in ns]
    plt.loglog(ns, errs, 'o-', label=nom)
plt.xlabel('n'); plt.ylabel('erreur en t=2'); plt.legend(); plt.grid(True)
plt.title('Ordres : Euler ~1, milieu/Heun ~2, RK4 ~4')
plt.show()""")

md(r"""## Récapitulatif

| Méthode | Schéma | Ordre |
|---|---|---|
| Euler explicite | $y + h f$ | 1 |
| Euler implicite | $y + h f(t_{i+1}, y_{i+1})$ → à résoudre | 1 |
| Point milieu | $y + h f(t+h/2, y + \frac h2 f)$ | 2 |
| Heun | $y + \frac h2 (f_1 + f_2)$ | 2 |
| Adams-Bashforth 2 | $y + \frac h2 (3f_i - f_{i-1})$ | 2 (multi-pas) |
| RK4 | $y + \frac h6 (k_1+2k_2+2k_3+k_4)$ | 4 |

**Réflexes :** explicite = utilise uniquement le passé (implicite : $f(t_{i+1}, y_{i+1})$ → nécessite résolution d'équation) ; réduire $h$ améliore la précision mais coûte plus de calculs ; vérifier avec `scipy.integrate.solve_ivp`.""")

nb.cells = C
nb.metadata["kernelspec"] = {"display_name": "Python 3 (ipykernel)", "language": "python", "name": "python3"}
nb.metadata["language_info"] = {"name": "python", "version": "3.13.0"}
nbf.write(nb, "/home/yannis/Documents/Cours-3IL/Semestre 3/Analyse Numérique/Aide-memoire/Notebooks/06_EDO.ipynb")
print("Notebook 06 écrit :", len(C), "cellules")
