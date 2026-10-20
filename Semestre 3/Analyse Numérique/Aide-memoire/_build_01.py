# Régénère le notebook 01 — exécuter avec : ../.venv/bin/python _build_01.py
import nbformat as nbf

nb = nbf.v4.new_notebook()
C = []
md = lambda s: C.append(nbf.v4.new_markdown_cell(s))
code = lambda s: C.append(nbf.v4.new_code_cell(s))

md(r"""# Aide-mémoire 01 — Résolution de systèmes linéaires

**Problème :** trouver $X$ tel que $AX = B$, avec $A$ matrice carrée $n\times n$ inversible, $B$ vecteur (ou matrice) connu(e).

**Deux familles de méthodes :**
- **Directes** : donnent la solution exacte (aux erreurs d'arrondi près) en un nombre fini d'opérations → Gauss, Gauss-Jordan, LU, Cholesky, Householder, Thomas.
- **Indirectes (itératives)** : construisent une suite $X^{(k)}$ qui converge vers la solution ; on s'arrête sur un critère de précision $\epsilon$ → Jacobi, Gauss-Seidel, relaxation, gradient.

**Conventions du notebook :** `A` est un `np.array` 2D de flottants, `B` un `np.array` 1D.

**Sommaire :**
1. Briques de base : descente (triang. inf.) et remontée (triang. sup.)
2. Pivot de Gauss (+ déterminant gratuit)
3. Gauss-Jordan *(non vu en cours)*
4. Décomposition LU (+ application : inverse, valeurs propres)
5. Cholesky
6. Householder / QR (annale 2024) + Gram-Schmidt *(non vu)*
7. Thomas — matrices tridiagonales *(non vu)*
8. Jacobi
9. Gauss-Seidel
10. Relaxation + Richardson *(non vu)*
11. Gradient à pas optimal (annale 2025)
12. Gradient conjugué *(non vu)*
13. Valeurs propres : méthode LR, puissance itérée (+ inverse, QR) *(non vu)*
14. Tableau récapitulatif""")

code("""# Imports
import numpy as np
import matplotlib.pyplot as plt
import scipy.linalg
import time""")

md(r"""## 1. Briques de base : descente et remontée

De nombreuses méthodes se ramènent à résoudre un système **triangulaire**.

**Descente** — $A$ triangulaire **inférieure** : on résout de la 1re à la dernière ligne :
$$x_i = \frac{b_i - \sum_{j=1}^{i-1} a_{ij}\,x_j}{a_{ii}}$$

**Remontée** — $A$ triangulaire **supérieure** : on résout de la dernière à la première ligne :
$$x_i = \frac{b_i - \sum_{j=i+1}^{n} a_{ij}\,x_j}{a_{ii}}$$

> **Réflexe d'examen :** dès qu'un énoncé produit une matrice triangulaire (LU, Cholesky, QR...), c'est l'une de ces deux fonctions qu'il faut réutiliser.""")

code("""def descente_tri(A, B):
    '''Résout AX=B pour A triangulaire INFÉRIEURE (substitution avant).'''
    n = A.shape[0]
    X = np.zeros(n)
    for i in range(n):
        X[i] = (B[i] - np.dot(A[i, :i], X[:i])) / A[i, i]
    return X

def remontee(A, B):
    '''Résout AX=B pour A triangulaire SUPÉRIEURE (substitution arrière).'''
    n = A.shape[0]
    X = np.zeros(n)
    for i in range(n - 1, -1, -1):
        X[i] = (B[i] - np.dot(A[i, i+1:], X[i+1:])) / A[i, i]
    return X""")

code("""# Vérification rapide des deux briques
L = np.array([[2.,0.,0.],[1.,3.,0.],[4.,1.,1.]])
U = np.array([[2.,1.,4.],[0.,3.,1.],[0.,0.,1.]])
b = np.array([2.,7.,8.])
print("descente_tri :", descente_tri(L, b))
print("remontee     :", remontee(U, b))
print("ref numpy    :", np.linalg.solve(L, b), np.linalg.solve(U, b))""")

md(r"""## 2. Pivot de Gauss (avec pivot partiel)

**Principe :** par combinaisons linéaires de lignes, transformer $A$ en matrice triangulaire supérieure (étape de **descente** = élimination), puis appliquer la **remontée**.

**Pivot partiel :** à l'étape $j$, on permute la ligne $j$ avec celle ayant le plus grand $|a_{ij}|$ ($i \ge j$). Numériquement indispensable : un petit pivot amplifie les erreurs d'arrondi.

Opérations élémentaires numpy utiles :
- permutation : `A[[i, j]] = A[[j, i]]`
- combinaison : `A[i] = A[i] - t * A[j]`""")

code("""def elimination_gauss(A, B):
    '''Étape de descente du pivot de Gauss (pivot partiel). Renvoie (A_tri, B_tri).'''
    A_tri = A.astype(float).copy()
    B_tri = B.astype(float).copy()
    n = A_tri.shape[0]
    for j in range(n - 1):
        # pivot partiel : ligne de plus grand |a_ij| parmi les lignes j..n-1
        p = j + np.argmax(np.abs(A_tri[j:, j]))
        A_tri[[j, p]] = A_tri[[p, j]]
        B_tri[[j, p]] = B_tri[[p, j]]
        for i in range(j + 1, n):
            t = A_tri[i, j] / A_tri[j, j]
            A_tri[i] = A_tri[i] - t * A_tri[j]
            B_tri[i] = B_tri[i] - t * B_tri[j]
    return A_tri, B_tri

def solveGauss(A, B):
    '''Solution exacte de AX=B par pivot de Gauss (pivot partiel).'''
    A_tri, B_tri = elimination_gauss(A, B)
    return remontee(A_tri, B_tri)""")

code("""# Test : système 3x3 de TP01
A = np.array([[1., -2., -1.], [2., -5., -4.], [-3., 1., -5.]])
B = np.array([2., 6., 1.])
X = solveGauss(A, B)
print("Gauss :", X)
print("numpy :", np.linalg.solve(A, B))
print("OK ?", np.allclose(X, np.linalg.solve(A, B)))""")

md(r"""### 2 bis. Bonus : déterminant par élimination de Gauss *(non vu)*

La descente de Gauss donne aussi $\det(A)$ **gratuitement** : le déterminant est le produit des pivots, multiplié par $(-1)^p$ où $p$ est le nombre de permutations de lignes effectuées (chaque permutation change le signe du déterminant).""")

code("""def det_gauss(A):
    '''det(A) via élimination de Gauss : produit des pivots x (-1)^permutations.'''
    M = A.astype(float).copy()
    n = M.shape[0]
    signe = 1
    for j in range(n - 1):
        p = j + np.argmax(np.abs(M[j:, j]))
        if np.isclose(M[p, j], 0):
            return 0.0                      # matrice singulière
        if p != j:
            M[[j, p]] = M[[p, j]]
            signe = -signe
        for i in range(j + 1, n):
            M[i] = M[i] - (M[i, j] / M[j, j]) * M[j]
    return signe * np.prod(np.diag(M))

print("det(Gauss) :", det_gauss(A), "| numpy :", np.linalg.det(A))""")

md(r"""## 3. Gauss-Jordan *(méthode non vue en cours)*

**Variante de Gauss** : on élimine **au-dessus et en dessous** du pivot, et on normalise chaque ligne par son pivot. La matrice devient l'**identité** et $B$ devient directement la solution (pas de remontée).

Bonus : appliqué au bloc $[A\,|\,I]$, il donne $A^{-1}$ directement.""")

code("""def gauss_jordan(A, B):
    '''Résout AX=B par élimination complète (réduit A à l'identité).'''
    M = np.hstack([A.astype(float), B.astype(float).reshape(-1, 1)])
    n = M.shape[0]
    for j in range(n):
        p = j + np.argmax(np.abs(M[j:, j]))          # pivot partiel
        M[[j, p]] = M[[p, j]]
        M[j] = M[j] / M[j, j]                        # normalisation du pivot à 1
        for i in range(n):
            if i != j:
                M[i] = M[i] - M[i, j] * M[j]         # élimination haut + bas
    return M[:, -1]

print("Gauss-Jordan :", gauss_jordan(A, B))""")

md(r"""## 4. Décomposition LU

**Principe :** $A = LU$ avec $L$ triangulaire inférieure (1 sur la diagonale) et $U$ triangulaire supérieure. Ensuite :
$$AX = B \iff \begin{cases} LY = B & \text{(descente)} \\ UX = Y & \text{(remontée)} \end{cases}$$

**Intérêt :** la décomposition n'est calculée **qu'une fois** → très rentable pour résoudre plusieurs systèmes $AX=B_k$, ou pour inverser $A$ (résoudre $Ax_i=e_i$ pour chaque colonne de $I$).""")

code("""def LU(A):
    '''Décomposition LU sans pivot : renvoie (L, U) avec L diag. de 1.'''
    n = A.shape[0]
    L = np.identity(n)
    U = np.zeros((n, n))
    for i in range(n):
        for j in range(i, n):
            U[i, j] = A[i, j] - np.dot(L[i, :i], U[:i, j])
        if np.isclose(U[i, i], 0):
            raise ValueError("Pivot nul : décomposition LU sans pivot impossible")
        for j in range(i + 1, n):
            L[j, i] = (A[j, i] - np.dot(L[j, :i], U[:i, i])) / U[i, i]
    return L, U

def solveLU(A, B):
    L, U = LU(A.astype(float))
    return remontee(U, descente_tri(L, B))""")

code("""# Test
A_lu = np.array([[-3., 1., -5.], [2., -5., -4.], [1., -2., -1.]])
L, U = LU(A_lu)
print("L*U == A ?", np.allclose(np.matmul(L, U), A_lu))
B_lu = np.array([2., 6., 1.])
print("solveLU :", solveLU(A_lu, B_lu), "| numpy :", np.linalg.solve(A_lu, B_lu))""")

md(r"""### 4 bis. Applications : inverse et valeurs propres

- **Inverse :** $A^{-1}$ s'obtient colonne par colonne en résolvant $Ax_i = e_i$ (la décomposition LU n'est faite qu'une fois).
- **Valeurs propres (méthode LR, vue en TP) :** itérer $A_{k+1} = U_k L_k$ où $A_k = L_k U_k$ ; $A_k$ converge vers une matrice triangulaire dont la diagonale contient les valeurs propres.""")

code("""def inverse(A):
    '''Inverse de A via une seule décomposition LU.'''
    n = A.shape[0]
    L, U = LU(A.astype(float))
    I = np.identity(n)
    A_inv = np.zeros((n, n))
    for i in range(n):
        A_inv[:, i] = remontee(U, descente_tri(L, I[:, i]))
    return A_inv

def valeurs_propres_LR(M, nb_iter):
    '''Méthode LR : valeurs propres sur la diagonale de la matrice limite.'''
    A_k = M.astype(float).copy()
    for _ in range(nb_iter):
        L, U = LU(A_k)
        A_k = np.matmul(U, L)
    return np.diag(A_k)

M = np.array([[1., 2.], [4., 3.]])
print("Inverse de M :")
print(inverse(M))
print("Check :", np.allclose(np.matmul(M, inverse(M)), np.identity(2)))
print("LR (20 it.) :", valeurs_propres_LR(M, 20), "| numpy :", np.linalg.eigvals(M))""")

md(r"""## 5. Cholesky

**Condition :** $A$ **symétrique définie positive** (vérifier `np.allclose(A, A.T)` et valeurs propres > 0).

**Principe :** $A = L\,{}^tL$ avec $L$ triangulaire inférieure (diagonale quelconque). Puis :
$$LY = B\ \text{(descente)}, \qquad {}^tLX = Y\ \text{(remontée)}$$

Formules de construction :
$$L_{ii} = \sqrt{A_{ii} - \sum_{k<i} L_{ik}^2}, \qquad L_{ji} = \frac{A_{ji} - \sum_{k<i} L_{jk}L_{ik}}{L_{ii}}$$""")

code("""def cholesky(A):
    '''Renvoie L triangulaire inférieure telle que A = L @ L.T (A sym. def. positive).'''
    n = A.shape[0]
    L = np.zeros((n, n))
    for i in range(n):
        L[i, i] = np.sqrt(A[i, i] - np.dot(L[i, :i], L[i, :i]))
        for j in range(i + 1, n):
            L[j, i] = (A[j, i] - np.dot(L[j, :i], L[i, :i])) / L[i, i]
    return L

def solveCholesky(A, B):
    L = cholesky(A.astype(float))
    return remontee(L.T, descente_tri(L, B))

A_c = np.array([[1.,1.,1.,1.],[1.,5.,5.,5.],[1.,5.,14.,14.],[1.,5.,14.,15.]])
B_c = np.array([1., 0., 0., 0.])
print("Cholesky :", solveCholesky(A_c, B_c), "| numpy :", np.linalg.solve(A_c, B_c))""")

md(r"""## 6. Householder / décomposition QR (annale 2024)

**Principe :** $A = QR$ avec $Q$ **orthogonale** ($Q^{-1} = {}^tQ$) et $R$ triangulaire supérieure. Le système devient :
$$\begin{cases} Qy = B \implies y = {}^tQ\,B & \text{(résolution gratuite !)} \\ Rx = y & \text{(remontée)} \end{cases}$$

L'algorithme construit des matrices de Householder $H_k = I - \dfrac{2}{\langle v,v\rangle}v\,{}^tv$ qui annulent successivement le sous-diagonal de chaque colonne.""")

code("""def decomposition_QR(A):
    '''QR par réflexions de Householder (algorithme de l'annale 2024).'''
    n = A.shape[0]
    A_copy = A.astype(float).copy()
    H = np.identity(n)
    v = np.zeros((n,))
    for k in range(n - 1):
        alpha = np.sqrt(sum(A_copy[i, k]**2 for i in range(k, n)))
        beta = alpha**2 - alpha * A_copy[k, k]
        v[k] = A_copy[k, k] - alpha
        for i in range(k + 1, n):
            v[i] = A_copy[i, k]
        for j in range(k, n):
            c = (1 / beta) * sum(v[i] * A_copy[i, j] for i in range(k, n))
            for i in range(k, n):
                A_copy[i, j] = A_copy[i, j] - c * v[i]
        for j in range(n):
            c = (1 / beta) * sum(v[i] * H[i, j] for i in range(k, n))
            for i in range(k, n):
                H[i, j] = H[i, j] - c * v[i]
    return np.transpose(H), A_copy   # Q = H^t, R = A_copy

def householder(A, B):
    Q, R = decomposition_QR(A)
    y = np.matmul(np.transpose(Q), B)   # Q orthogonale -> Q^-1 = Q^t
    return remontee(R, y)

A_h = np.array([[-4.,20.,35.,5.],[-4.,-30.,-15.,55.],[-8.,40.,-80.,-65.],[23.,-15.,30.,15.]])
B_h = np.array([-29., 121., -58., 23.])
print("Householder :", householder(A_h, B_h))
print("numpy       :", np.linalg.solve(A_h, B_h))
Q, R = decomposition_QR(A_h)
print("Q orthogonale ?", np.allclose(np.linalg.inv(Q), Q.T))""")

md(r"""### 6 bis. Autre décomposition QR : Gram-Schmidt *(non vu)*

Alternative à Householder pour $A = QR$ : on **orthonormalise les colonnes** $a_j$ de $A$ par le procédé de Gram-Schmidt :
$$u_j = a_j - \sum_{i<j} \langle a_j, q_i\rangle\, q_i, \qquad q_j = \frac{u_j}{\|u_j\|}$$
$Q$ contient les $q_j$ en colonnes et $R = {}^tQ\,A$ est triangulaire supérieure. (Version « modifiée » : on retranche les projections au fur et à mesure — plus stable numériquement.)""")

code("""def qr_gram_schmidt(A):
    '''QR par Gram-Schmidt modifié : colonnes de Q orthonormées, R triang. sup.'''
    A = A.astype(float)
    n = A.shape[1]
    Q = A.copy()
    R = np.zeros((n, n))
    for j in range(n):
        for i in range(j):
            R[i, j] = np.dot(Q[:, i], Q[:, j])   # <a_j, q_i>
            Q[:, j] = Q[:, j] - R[i, j] * Q[:, i]
        R[j, j] = np.linalg.norm(Q[:, j])
        Q[:, j] = Q[:, j] / R[j, j]
    return Q, R

Qs, Rs = qr_gram_schmidt(A_h)
print("Q orthogonale ?", np.allclose(Qs.T @ Qs, np.identity(4)))
print("QR = A ?", np.allclose(Qs @ Rs, A_h))
print("Solve QR-GS :", remontee(Rs, Qs.T @ B_h))""")

md(r"""## 7. Méthode de Thomas — matrices tridiagonales *(non vu)*

Pour $A$ **tridiagonale** (sous-diagonale $a$, diagonale $d$, sur-diagonale $c$), Gauss se simplifie en deux balayages en $O(n)$ :
$$c'_i = \frac{c_i}{d_i - a_i c'_{i-1}}, \qquad b'_i = \frac{b_i - a_i b'_{i-1}}{d_i - a_i c'_{i-1}}$$
puis remontée : $x_n = b'_n$, $x_i = b'_i - c'_i x_{i+1}$.""")

code("""def thomas(a, d, c, b):
    '''AX=B pour tridiagonale : a=sous-diag (n-1), d=diag (n), c=sur-diag (n-1), b=second membre.'''
    n = len(d)
    cp = np.zeros(n - 1); bp = np.zeros(n)
    cp[0] = c[0] / d[0]; bp[0] = b[0] / d[0]
    for i in range(1, n - 1):
        m = d[i] - a[i-1] * cp[i-1]
        cp[i] = c[i] / m
        bp[i] = (b[i] - a[i-1] * bp[i-1]) / m
    bp[n-1] = (b[n-1] - a[n-2] * bp[n-2]) / (d[n-1] - a[n-2] * cp[n-2])
    x = np.zeros(n); x[-1] = bp[-1]
    for i in range(n - 2, -1, -1):
        x[i] = bp[i] - cp[i] * x[i+1]
    return x

# Test
n = 5
a_t = np.ones(n-1); d_t = 4*np.ones(n); c_t = np.ones(n-1); b_t = np.ones(n)
A_t = np.diag(d_t) + np.diag(a_t, -1) + np.diag(c_t, 1)
print("Thomas :", thomas(a_t, d_t, c_t, b_t))
print("numpy  :", np.linalg.solve(A_t, b_t))""")

md(r"""## 8. Méthode de Jacobi (indirecte)

**Idée :** isoler $x_i$ dans la $i$-ème équation : $x_i^{(k+1)} = \dfrac{b_i - \sum_{j \ne i} a_{ij}x_j^{(k)}}{a_{ii}}$. Toutes les composantes utilisent l'itéré **précédent**.

**Arrêt :** $\|X^{(k+1)} - X^{(k)}\| < \epsilon$ + garde-fou `n_iter < 1000`.""")

code("""def Jacobi(A, B, epsilon):
    n = len(A)
    X = np.zeros(n)
    X_next = X.copy()
    erreur = epsilon + 1
    n_iter = 0
    while erreur > epsilon and n_iter < 1000:
        X = X_next.copy()
        for i in range(n):
            s = sum(A[i, j] * X[j] for j in range(n) if j != i)
            X_next[i] = (B[i] - s) / A[i, i]
        erreur = np.linalg.norm(X_next - X)
        n_iter += 1
    return X_next, n_iter""")

md(r"""## 9. Méthode de Gauss-Seidel (indirecte)

Identique à Jacobi, mais utilise **immédiatement** les composantes déjà mises à jour ($x_j^{(k+1)}$ pour $j<i$) → converge généralement ~2x plus vite.""")

code("""def Gauss_Seidel(A, B, epsilon):
    n = len(A)
    X = np.zeros(n)
    erreur = epsilon + 1
    n_iter = 0
    while erreur > epsilon and n_iter < 1000:
        X_old = X.copy()
        for i in range(n):
            s = sum(A[i, j] * X[j] for j in range(n) if j != i)  # X déjà mis à jour pour j<i
            X[i] = (B[i] - s) / A[i, i]
        erreur = np.linalg.norm(X - X_old)
        n_iter += 1
    return X, n_iter""")

md(r"""## 10. Méthode de relaxation (SOR)

Généralisation de Gauss-Seidel avec un paramètre $\omega \in\, ]0,2[$ :
$$x_i^{(k+1)} = (1-\omega)\,x_i^{(k)} + \frac{\omega}{a_{ii}}\Big(b_i - \sum_{j<i} a_{ij}x_j^{(k+1)} - \sum_{j>i} a_{ij}x_j^{(k)}\Big)$$
$\omega = 1$ → Gauss-Seidel ; $\omega$ bien choisi accélère fortement la convergence.""")

code("""def Relaxation(A, B, omega, epsilon):
    n = len(A)
    X = np.zeros(n)
    erreur = epsilon + 1
    n_iter = 0
    while erreur > epsilon and n_iter < 1000:
        X_old = X.copy()
        for i in range(n):
            s1 = sum(A[i, j] * X[j] for j in range(i))        # nouvelles valeurs
            s2 = sum(A[i, j] * X_old[j] for j in range(i+1, n)) # anciennes valeurs
            X[i] = (1 - omega) * X_old[i] + omega / A[i, i] * (B[i] - s1 - s2)
        erreur = np.linalg.norm(X - X_old)
        n_iter += 1
    return X, n_iter""")

code("""# Comparaison des trois méthodes itératives
A_it = np.array([[4., 1., 1.], [1., 4., 1.], [1., 1., 4.]])
B_it = np.array([6., 6., 6.])
sol = np.linalg.solve(A_it, B_it)
eps = 1e-8
print("exacte :", sol)
print("Jacobi       :", Jacobi(A_it, B_it, eps))
print("Gauss-Seidel :", Gauss_Seidel(A_it, B_it, eps))
print("Relaxation   :", Relaxation(A_it, B_it, 1.2, eps))""")

md(r"""### 10 bis. Méthode de Richardson *(non vu)*

La méthode itérative la plus simple : $X^{(k+1)} = X^{(k)} + \alpha\,(B - AX^{(k)})$ — on avance dans la direction du résidu $R = B - AX$ avec un pas $\alpha$ fixe. Converge si le rayon spectral $\rho(I - \alpha A) < 1$ (pour $A$ sym. def. pos., prendre $\alpha < 2/\lambda_{max}$).""")

code("""def richardson(A, B, alpha, epsilon):
    n = len(A)
    X = np.zeros(n)
    erreur = epsilon + 1
    n_iter = 0
    while erreur > epsilon and n_iter < 10000:
        X_next = X + alpha * (B - np.matmul(A, X))
        erreur = np.linalg.norm(X_next - X)
        X = X_next
        n_iter += 1
    return X, n_iter

print("Richardson :", richardson(A_it, B_it, 0.15, eps))""")

md(r"""## 11. Gradient à pas optimal (annale 2025)

Méthode **indirecte** : on minimise $J(X) = \frac{1}{2}\langle AX,X\rangle - \langle B,X\rangle$ dont le minimum est la solution de $AX=B$ (pour $A$ symétrique définie positive). En posant le résidu $R = B - AX$ :
$$\alpha = \frac{\|R\|^2}{\langle AR, R\rangle}, \qquad X \leftarrow X + \alpha R, \qquad R \leftarrow R - \alpha AR$$
Arrêt quand $\|X^{(k+1)}-X^{(k)}\| < \epsilon$.""")

code("""def gradient_pas_optimal(A, B, epsilon):
    erreur = 2 * epsilon
    n_iter = 0
    n = len(A)
    X = np.zeros(n)                      # ou np.random.rand(n)
    R = B - np.matmul(A, X)
    while erreur > epsilon and n_iter < 1000:
        alpha = np.linalg.norm(R)**2 / np.dot(np.matmul(A, R), R)
        X_next = X + alpha * R
        R = R - alpha * np.matmul(A, R)
        erreur = np.linalg.norm(X_next - X)
        X = X_next
        n_iter += 1
    return X, n_iter

A_g = np.array([[2.,2.,2.,2.],[2.,10.,10.,10.],[2.,10.,28.,28.],[2.,10.,28.,30.]])
B_g = np.array([5., 0., 0., 0.])
X_g, it = gradient_pas_optimal(A_g, B_g, 1e-4)
print("gradient :", X_g, f"({it} itérations)")
print("numpy    :", np.linalg.solve(A_g, B_g))""")

md(r"""## 12. Gradient conjugué *(non vu)*

Amélioration du gradient à pas optimal pour $A$ symétrique définie positive : les directions de descente $D_k$ sont **A-conjuguées** ($\langle AD_i, D_j\rangle = 0$). Converge en **au plus $n$ itérations** en arithmétique exacte.

$$R_0 = B - AX_0,\ D_0 = R_0;\quad \alpha = \frac{\langle R,R\rangle}{\langle AD, D\rangle},\ X \leftarrow X+\alpha D,\ R^+ = R - \alpha AD,\ \beta = \frac{\langle R^+,R^+\rangle}{\langle R,R\rangle},\ D \leftarrow R^+ + \beta D$$""")

code("""def gradient_conjugue(A, B, epsilon):
    n = len(A)
    X = np.zeros(n)
    R = B - np.matmul(A, X)
    D = R.copy()
    n_iter = 0
    while np.linalg.norm(R) > epsilon and n_iter < 1000:
        AD = np.matmul(A, D)
        alpha = np.dot(R, R) / np.dot(AD, D)
        X = X + alpha * D
        R_new = R - alpha * AD
        beta = np.dot(R_new, R_new) / np.dot(R, R)
        D = R_new + beta * D
        R = R_new
        n_iter += 1
    return X, n_iter

X_c, it_c = gradient_conjugue(A_g, B_g, 1e-10)
print("conjugué :", X_c, f"({it_c} itérations)")""")

md(r"""## 13. Valeurs propres : méthode de la puissance itérée *(non vu)*

En plus de la méthode LR (section 4 bis), la **puissance itérée** donne la valeur propre **dominante** (plus grande en module) et son vecteur propre :
$$X_{k+1} = \frac{AX_k}{\|AX_k\|}, \qquad \lambda \approx \frac{\langle AX_k, X_k\rangle}{\langle X_k, X_k\rangle}\ \text{(quotient de Rayleigh)}$$""")

code("""def puissance_iteree(A, nb_iter):
    n = A.shape[0]
    x = np.ones(n) / np.sqrt(n)
    for _ in range(nb_iter):
        x = np.matmul(A, x)
        x = x / np.linalg.norm(x)
    lam = np.dot(np.matmul(A, x), x) / np.dot(x, x)   # quotient de Rayleigh
    return lam, x

lam, vec = puissance_iteree(M, 50)
print("Valeur propre dominante :", lam, "| vecteur propre :", vec)
print("numpy :", np.linalg.eigvals(M))""")

md(r"""### 13 bis. Variantes des valeurs propres *(non vues)*

- **Puissance itérée inverse** : itérer avec $A^{-1}$ → la **plus petite** valeur propre en module. On résout $Ax_{k+1} = x_k$ à chaque pas (une seule décomposition LU suffit !).
- **Algorithme QR** : généralisation de la méthode LR — $A_{k+1} = R_kQ_k$ où $A_k = Q_kR_k$ ; la diagonale de la matrice limite contient les valeurs propres (converge pour les valeurs propres réelles de modules distincts).""")

code("""def puissance_iteree_inverse(A, nb_iter):
    '''Plus petite valeur propre en module : itère x <- A^-1 x / norm.'''
    n = A.shape[0]
    x = np.ones(n) / np.sqrt(n)
    L, U = LU(A.astype(float))          # une seule factorisation
    for _ in range(nb_iter):
        x = remontee(U, descente_tri(L, x))   # résout A x_new = x
        x = x / np.linalg.norm(x)
    lam = np.dot(np.matmul(A, x), x) / np.dot(x, x)
    return lam, x

def valeurs_propres_QR(M, nb_iter):
    '''Algorithme QR : A_{k+1} = R_k Q_k ; valeurs propres sur la diagonale.'''
    A_k = M.astype(float).copy()
    for _ in range(nb_iter):
        Q, R = qr_gram_schmidt(A_k)
        A_k = np.matmul(R, Q)
    return np.diag(A_k)

lam_inv, vec_inv = puissance_iteree_inverse(M, 50)
print("Plus petite vp (inverse) :", lam_inv, "| numpy :", np.linalg.eigvals(M))
print("QR (50 it.) :", valeurs_propres_QR(M, 50))""")

md(r"""## 14. Récapitulatif

| Méthode | Type | Conditions | Point clé exam |
|---|---|---|---|
| Remontée / descente | brique | $A$ triangulaire, diag. $\ne 0$ | réutilisée par LU, Cholesky, QR |
| Pivot de Gauss | directe | $A$ inversible | descente (pivot partiel) + remontée ; det gratuit |
| Gauss-Jordan | directe | $A$ inversible | réduit à $I$, donne aussi $A^{-1}$ |
| LU | directe | pivots $\ne 0$ (sinon pivoter) | $LY=B$ puis $UX=Y$ ; 1 seule décomposition |
| Cholesky | directe | $A$ sym. **définie positive** | $A=L\,{}^tL$ |
| Householder (QR) | directe | $A$ inversible | $Q$ orthogonale $\Rightarrow y={}^tQB$ |
| Gram-Schmidt (QR) | directe | $A$ inversible | orthonormalise les colonnes, $R={}^tQA$ |
| Thomas | directe | $A$ tridiagonale | $O(n)$ |
| Jacobi | indirecte | souvent diag. dominante | tout depuis $X^{(k)}$ |
| Gauss-Seidel | indirecte | idem | réutilise les $x_i$ à jour |
| Relaxation | indirecte | $0 < \omega < 2$ | $\omega=1$ ⇔ Gauss-Seidel |
| Richardson | indirecte | $\rho(I-\alpha A)<1$ | $X \leftarrow X + \alpha(B-AX)$ |
| Gradient pas optimal | indirecte | $A$ sym. def. pos. | $R=B-AX$, $\alpha=\|R\|^2/\langle AR,R\rangle$ |
| Gradient conjugué | indirecte | $A$ sym. def. pos. | converge en $\le n$ itérations |

**Réflexes :**
- Vérifier toujours avec `np.linalg.solve(A, B)` et `np.allclose(x1, x2)`.
- Une matrice triangulaire → remontée ou descente, **jamais** d'inversion explicite.
- $A^{-1}$ ne se calcule presque jamais : on résout $n$ systèmes (méthode LU).""")

nb.cells = C
nb.metadata["kernelspec"] = {"display_name": "Python 3 (ipykernel)", "language": "python", "name": "python3"}
nb.metadata["language_info"] = {"name": "python", "version": "3.13.0"}
nbf.write(nb, "/home/yannis/Documents/Cours-3IL/Semestre 3/Analyse Numérique/Aide-memoire/Notebooks/01_Systemes_lineaires.ipynb")
print("Notebook 01 écrit :", len(C), "cellules")
