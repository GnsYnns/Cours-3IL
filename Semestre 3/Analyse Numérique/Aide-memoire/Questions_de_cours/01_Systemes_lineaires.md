# Questions de cours — Systèmes linéaires

## Fiche de synthèse

### Vocabulaire et propriétés
- **Matrice triangulaire supérieure** : $a_{ij}=0$ pour $i>j$ → résolution par **remontée** (de la dernière à la première ligne).
- **Matrice triangulaire inférieure** : $a_{ij}=0$ pour $i<j$ → résolution par **descente**.
- **Matrice orthogonale** $Q$ : ${}^tQ\,Q = I$, donc $Q^{-1} = {}^tQ$. Résoudre $Qy=B$ est « gratuit » : $y = {}^tQ\,B$.
- **Matrice symétrique définie positive** : ${}^tA = A$ et ${}^txAx > 0$ pour tout $x\ne0$ (équiv. valeurs propres $>0$) → condition pour Cholesky et les méthodes de gradient.
- **Diagonale dominante** : $|a_{ii}| > \sum_{j\ne i}|a_{ij}|$ → condition suffisante de convergence de Jacobi/Gauss-Seidel.
- $A$ inversible ⟺ $\det(A)\ne0$ ⟺ système $AX=B$ à solution unique $X=A^{-1}B$.

### Les méthodes en une phrase
| Méthode | Idée clé | Systèmes à résoudre |
|---|---|---|
| Pivot de Gauss | triangulariser par combinaisons de lignes (descente) puis remontée | $A_{tri}X = B_{tri}$ |
| LU | $A = LU$ | $LY=B$ (descente) puis $UX=Y$ (remontée) |
| Cholesky | $A = L\,{}^tL$ ($A$ sym. def. pos.) | $LY=B$ puis ${}^tLX=Y$ |
| Householder (QR) | $A = QR$, $Q$ orthogonale | $Qy=B$ → $y={}^tQB$ ; $RX=y$ (remontée) |
| Jacobi | $x_i \leftarrow (b_i - \sum_{j\ne i}a_{ij}x_j)/a_{ii}$ tout depuis l'itéré précédent | — |
| Gauss-Seidel | idem mais réutilise les $x_i$ déjà mis à jour | — |
| Relaxation | Gauss-Seidel pondéré par $\omega\in]0,2[$ | — |
| Gradient pas optimal | descente de gradient sur $J(X)=\frac12\langle AX,X\rangle-\langle B,X\rangle$ | — |

### Pourquoi le pivot partiel ?
Mathématiquement tous les pivots non nuls sont équivalents, mais numériquement un **petit pivot** amplifie les erreurs d'arrondi (division par un nombre proche de 0). On choisit donc le plus grand élément en valeur absolue dans la colonne sous la diagonale.

**Pivot partiel vs pivot total** (cité au CM01) :
- **Partiel** : on permute uniquement des **lignes** (max dans la colonne $j$, lignes $j..n$). C'est celui implémenté en TP.
- **Total** : on cherche le max dans **toute la sous-matrice** $A[j:, j:]$ et on permute lignes **et colonnes**. Les permutations de colonnes échangent les inconnues → il faut mémoriser l'ordre des $x_i$ pour rétablir la solution. Plus stable, mais plus coûteux.

### Normes vectorielles et matricielles
| Norme | Vecteur $x$ | Matrice $A$ | numpy |
|---|---|---|---|
| 1 | $\sum|x_i|$ | $\max_j \sum_i |a_{ij}|$ (sommes de colonnes) | `np.linalg.norm(A,1)` |
| 2 (euclidienne) | $\sqrt{\sum x_i^2}$ | $\sqrt{\rho({}^tA A)}$ = plus grande valeur singulière | `np.linalg.norm(A,2)` |
| ∞ | $\max_i|x_i|$ | $\max_i \sum_j |a_{ij}|$ (sommes de lignes) | `np.linalg.norm(A,np.inf)` |
| Frobenius | — | $\sqrt{\sum_{i,j} a_{ij}^2}$ | `np.linalg.norm(A,'fro')` |

Norme **subordonnée** : $\|Ax\| \le \|A\|\,\|x\|$ — c'est ce qui justifie les majorations d'erreur.

### Rayon spectral et convergence des méthodes itératives *(théorème du CM02)*
- **Rayon spectral** : $\rho(A) = \max_i|\lambda_i|$ (module de la plus grande valeur propre).
- Toute méthode itérative s'écrit $A = M - N$ : $M X_{k+1} = N X_k + B$, soit $X_{k+1} = M^{-1}N X_k + M^{-1}B$.
- **Théorème** : la méthode converge **pour tout** $X_0$ ⟺ $\boxed{\rho(M^{-1}N) < 1}$.
- Correspondances : Jacobi → $M = D$ ; Gauss-Seidel → $M = D - E$ ; plus $\rho$ est proche de 0, plus la convergence est rapide.
- La diagonale strictement dominante est une **condition suffisante** (plus simple à vérifier) qui implique $\rho < 1$.

### Conditionnement
- $\kappa(A) = \|A\|\,\|A^{-1}\| \ge 1$ — `np.linalg.cond(A)` (en norme 2 par défaut).
- Il mesure la **sensibilité de la solution aux perturbations des données** : $\frac{\|\delta x\|}{\|x\|} \lesssim \kappa(A)\left(\frac{\|\delta b\|}{\|b\|} + \frac{\|\delta A\|}{\|A\|}\right)$.
- $\kappa \approx 1$ → bien conditionnée ; $\kappa \gg 1$ → matrice **mal conditionnée** : même un bon algorithme donne un résultat très incertain.
- Lien avec les méthodes : les factorisations orthogonales (QR, Householder) sont numériquement plus **stables** car $\kappa(Q)=1$ ; passer par les équations normales ${}^tAA\,X={}^tAB$ élève $\kappa$ au carré.

## Q&R d'entraînement

**Q — Avec $A = QR$, quels sont les deux systèmes linéaires à résoudre à la place de $AX=B$ ?** *(annale 2024)*
> On résout successivement $Qy = B$ puis $RX = y$, car $AX = QRX = B \iff RX = y$ avec $Qy = B$.

**Q — En quoi le caractère triangulaire supérieur de $R$ simplifie-t-il le problème ? Quel algorithme utiliser ?** *(annale 2024)*
> Une matrice triangulaire supérieure se résout directement par l'algorithme de **remontée** : on calcule $x_n$ puis on remonte ligne par ligne, chaque inconnue ne dépendant que des précédemment calculées.

**Q — Comment le système $Qy=B$ se résout-il très simplement grâce aux propriétés de $Q$ ?** *(annale 2024)*
> $Q$ est orthogonale donc $Q^{-1}={}^tQ$ : $Qy=B \iff y = Q^{-1}B = {}^tQ\,B$, une simple multiplication matrice-vecteur sans résolution.

**Q — Le gradient à pas optimal est-il une méthode directe ou indirecte ?** *(annale 2025)*
> Indirecte : c'est un algorithme itératif qui construit une suite $X^{(k)}$ convergeant vers la solution, arrêtée sur un critère $\epsilon$ — on ne connaît pas le nombre d'itérations à l'avance.

**Q — Quand utilise-t-on le pivot partiel dans la méthode de Gauss ?**
> À chaque étape $j$ de la descente : on recherche, parmi les lignes $j$ à $n$, celle dont le terme $a_{ij}$ est le plus grand en valeur absolue, et on la permute avec la ligne $j$ avant l'élimination.

**Q — Pourquoi préférer une décomposition (LU, Cholesky, QR) à l'inversion explicite de $A$ ?**
> Calculer $A^{-1}$ coûte plus cher et propage plus d'erreurs d'arrondi. De plus, la décomposition n'est calculée qu'une fois : résoudre plusieurs systèmes $AX=B_k$ ne coûte alors que des descentes/remontées.

**Q — À quelle condition peut-on appliquer la méthode de Cholesky ?**
> La matrice $A$ doit être **symétrique définie positive**. On peut le vérifier par `np.allclose(A, A.T)` et en contrôlant que ses valeurs propres sont strictement positives.

**Q — Quelle condition garantit la convergence des méthodes de Jacobi / Gauss-Seidel ?**
> Une condition suffisante classique : $A$ à **diagonale strictement dominante** (le terme diagonal de chaque ligne est, en valeur absolue, supérieur à la somme des autres). Pour la relaxation, on demande en plus $0 < \omega < 2$.

**Q — Dans la relaxation, que se passe-t-il pour $\omega = 1$ ?**
> On retombe exactement sur la méthode de Gauss-Seidel : la relaxation est une généralisation pondérée.

**Q — Comment calculer $A^{-1}$ à l'aide d'une méthode de résolution de systèmes ?**
> Chaque colonne $x_i$ de $A^{-1}$ vérifie $Ax_i = e_i$ (colonnes de l'identité). On résout donc $n$ systèmes — idéalement avec une **seule** décomposition LU réutilisée pour chaque $e_i$.

**Q — Quelle est la condition nécessaire et suffisante de convergence d'une méthode itérative $X_{k+1} = M^{-1}N X_k + M^{-1}B$ ?**
> Le rayon spectral de la matrice d'itération doit être strictement inférieur à 1 : $\rho(M^{-1}N) < 1$. C'est le théorème du cours ; la diagonale dominante n'en est qu'une condition suffisante.

**Q — Qu'est-ce que le conditionnement d'une matrice et pourquoi est-il important ?**
> $\kappa(A) = \|A\|\,\|A^{-1}\| \ge 1$ majore l'amplification des erreurs des données dans la solution : si $\kappa$ est grand, une petite perturbation de $B$ (ou d'arrondi) peut produire une grande erreur sur $X$, quel que soit l'algorithme utilisé.

**Q — Quelle est la différence entre pivot partiel et pivot total ?**
> Le pivot partiel ne permute que des lignes (max dans la colonne courante). Le pivot total cherche le max dans toute la sous-matrice restante et permute lignes **et** colonnes — les échanges de colonnes permutent les inconnues, qu'il faut réordonner à la fin. Il est plus stable mais plus coûteux.

**Q — Pourquoi les méthodes basées sur des matrices orthogonales (QR, Householder) sont-elles numériquement stables ?**
> Parce qu'une matrice orthogonale préserve la norme euclidienne ($\|Qx\| = \|x\|$) et a un conditionnement $\kappa(Q)=1$ : elle n'amplifie pas les erreurs d'arrondi lors des multiplications.

**Q — Comment calculer le déterminant de $A$ à partir du pivot de Gauss ?**
> Le déterminant est le produit des pivots après élimination, multiplié par $(-1)^p$ où $p$ est le nombre de permutations de lignes effectuées. Vérification : `np.linalg.det(A)`.

**Q — Que calculent respectivement la méthode de la puissance et la méthode de la puissance inverse ?**
> La puissance itérée ($x_{k+1} = Ax_k/\|Ax_k\|$) converge vers la **plus grande** valeur propre en module ; la puissance **inverse** (itérer avec $A^{-1}$, i.e. résoudre $Ax_{k+1} = x_k$ à chaque pas) converge vers la **plus petite** en module.
