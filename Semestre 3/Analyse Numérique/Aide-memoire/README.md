# Aide-mémoire — Analyse Numérique (EI1)

Dossier de révision pour l'évaluation individuelle, construit à partir des CM 01–05, TP 01–05 et des annales EI1 2024/2025.

## Contenu

### Notebooks (`Notebooks/`) — tous pré-exécutés

| Notebook | Méthodes couvertes | Sources |
|---|---|---|
| `01_Systemes_lineaires.ipynb` | descente/remontée, pivot de Gauss (+ déterminant\*), Gauss-Jordan\*, LU (+ inverse, valeurs propres LR), Cholesky, Householder/QR (annale 2024), **Gram-Schmidt/QR\***, Thomas\*, Jacobi, Gauss-Seidel, relaxation, Richardson\*, gradient à pas optimal (annale 2025), gradient conjugué\*, puissance itérée\*, **puissance inverse\***, **QR valeurs propres\*** | TP01, TP02, CM01, CM02 |
| `02_Equations_non_lineaires.ipynb` | dichotomie, regula falsi\*, sécante, Newton, point fixe, **Steffensen\***, **Newton multidimensionnel\***, références scipy (`brentq`, `fsolve`, `np.roots`) | TP03, CM03 |
| `03_Interpolation.ipynb` | Lagrange, Newton/différences divisées, Runge, Tchebychev (annale 2025), Bernstein (annale 2025), **Neville\***, **Bézier\***, Hermite\*, splines\* | TP04, CM04 |
| `04_Integration.ipynb` | rectangles, trapèzes, Simpson, trapèzes corrigés (annale 2024), **Newton-Cotes général\* (Simpson 3/8, Boole)**, **Gauss-Legendre n points\***, **Monte-Carlo\***, Romberg\* | annale 2024 |
| `05_Approximation.ipynb` | régression linéaire, résidus/MSE/R², moindres carrés polynomiaux, **linéarisation\* ($ae^{bx}$, $ax^b$)**, **moindres carrés à base $\phi_k$ quelconque\***, `np.polyfit` | TP05, CM05 |
| `06_EDO.ipynb` | Euler explicite, **Euler implicite\***, point milieu, Heun, RK4, **Adams-Bashforth\* (multi-pas)** | *(hors programme — au cas où)* |

\* méthode non vue en cours/TP/annales — incluse car le contrôle introduit chaque année des méthodes nouvelles dont l'énoncé donne la formule.

Chaque méthode suit le même gabarit : **principe & formules → conditions/pièges → implémentation → exemple vérifié** (`np.linalg.solve`, `scipy`).

### Questions de cours (`Questions_de_cours/`)

Un fichier par thème, chacun avec **fiche de synthèse** (définitions, théorèmes, formules) + **Q&R d'entraînement** (vraies questions d'annales + questions probables, réponses rédigées). Le `00_Generalites_methodologie.md` couvre les questions transversales (directe vs indirecte, critères d'arrêt, méthodologie pseudo-code → code, checklist de fin d'exam).

## Ce qui est tombé aux annales

- **EI1 2024** : Ex1 Householder/QR (systèmes linéaires) ; Ex2 trapèzes corrigés (intégration — jamais vue en cours !)
- **EI1 2025** : Ex1 Tchebychev + Bernstein (interpolation) ; Ex2 gradient à pas optimal (systèmes linéaires)

→ Le contrôle présente une **méthode nouvelle** avec sa formule : savoir lire un pseudo-code et traduire une formule en boucle est la compétence clé.

## Antisèche numpy / scipy

```python
import numpy as np, matplotlib.pyplot as plt, scipy as sc, math

# Matrices
A = np.array([[1.,2.],[3.,4.]], dtype=float)   # dtype=float indispensable !
A.shape[0]          # nb lignes          A[i,j]  élément
A[i]                # ligne i            A[:,j]  colonne j
A.copy()            # copie (sinon vue !)  A[[i,j]] = A[[j,i]]  permuter lignes
np.identity(n)      # I_n                np.zeros(n) / np.zeros((n,n))
np.transpose(A) / A.T                    np.matmul(A,B) / A @ B
np.dot(u,v)         # produit scalaire   np.linalg.norm(v)    norme
np.linspace(a,b,n)  # n points           np.arange(a,b,pas)
np.diag(A)          # diagonale          np.hstack / vstack

# Vérifications (à mettre systématiquement)
np.linalg.solve(A,B)          # solution de référence
np.allclose(x1, x2)           # comparaison approchée
np.linalg.inv(A) ; np.linalg.eigvals(A) ; np.linalg.det(A)
np.linalg.cond(A)             # conditionnement
np.linalg.norm(A,1/2/np.inf/'fro')   # normes matricielles
sc.linalg.qr(A)               # Q,R
sc.optimize.newton(f, x0, fprime=df, tol=eps)
sc.optimize.brentq(f, a, b) ; sc.optimize.fsolve(f, X0)
np.roots([1,0,-2])            # racines de x^2 - 2
np.polyfit(x, y, deg)         # régression/moindres carrés
np.polynomial.legendre.leggauss(n)   # points & poids de Gauss
sc.integrate.quad(f, a, b)    # -> (valeur, err)
sc.interpolate.CubicSpline(x_i, y_i) ; sc.integrate.solve_ivp(f,(t0,tf),[y0])

# Erreur & graphiques
abs(exact - approx) ; np.max(...) ; np.mean(...)
plt.plot(x,y,label='...') ; plt.scatter(x,y) ; plt.legend() ; plt.grid(True)
plt.loglog(x,y) ; plt.semilogx(x,y) ; plt.semilogy(x,y) ; plt.show()
```

## Réflexes d'exam

1. **Lire la signature** de la fonction demandée et la respecter à la lettre.
2. Traduire le pseudo-code : somme → `res = 0` + `res +=` ; produit → `prod = 1` + `prod *=` ; boucle inconnue → `while erreur > epsilon and n_iter < 1000`.
3. Matrice triangulaire → `remontee`/`descente_tri` (copier depuis le notebook 01).
4. Vérifier : `np.linalg.solve`, `scipy.*`, ou calcul manuel quand demandé.
5. Rédiger les réponses (`**Réponse :**` avec vocabulaire précis), ou écrire `voir sur feuille`.
6. Redémarrer le kernel et tout ré-exécuter avant de rendre.
