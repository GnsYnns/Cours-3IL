# Généralités & méthodologie d'exam

## Fiche de synthèse

### Méthode directe vs méthode indirecte
- **Directe** : fournit la solution **exacte** (aux erreurs d'arrondi près) en un nombre **fini** d'opérations. Ex. : pivot de Gauss, LU, Cholesky, QR.
- **Indirecte (itérative)** : construit une suite de solutions **approchées** qui convergent vers la solution ; on arrête sur un critère de précision $\epsilon$ (nombre d'itérations **inconnu à l'avance**). Ex. : Jacobi, Gauss-Seidel, relaxation, gradient, dichotomie, Newton.

> *Question d'annale 2025 : « s'agit-il d'une méthode directe ou indirecte ? » — Réponse attendue : indirecte, car l'algorithme itère jusqu'à atteindre une précision $\epsilon$, sans connaître à l'avance le nombre d'itérations.*

### Critères d'arrêt rencontrés dans le cours
| Critère | Utilisé dans |
|---|---|
| $\|X^{(k+1)} - X^{(k)}\| < \epsilon$ | Jacobi, Gauss-Seidel, relaxation, gradient |
| $\|f(x_k)\| < \epsilon$ ou $\|x_{k+1}-x_k\|<\epsilon$ | dichotomie, Newton, sécante, point fixe |
| nombre d'itérations fixé | méthode LR (valeurs propres) |

Toujours ajouter un **garde-fou** `n_iter < 1000` (ou `max_iter`) contre la divergence.

### Ordre de convergence (p)
L'erreur vérifie approximativement $e_{k+1} \approx C\,e_k^p$ :
- $p=1$ : linéaire (dichotomie ÷2, point fixe, Jacobi)
- $p \approx 1{,}62$ : sécante
- $p=2$ : quadratique (Newton)
Pour l'intégration/EDO : erreur globale en $O(h^p)$ — se lit comme la **pente** d'une courbe d'erreur en échelle log-log.

### Méthodologie : implémenter un algorithme donné en pseudo-code/image
1. Repérer les **entrées/sorties** (signature demandée dans l'énoncé : la respecter à la lettre).
2. Identifier initialisation, boucle, critère d'arrêt, valeur renvoyée.
3. Traduire les notations : $\langle u,v\rangle$ → `np.dot(u,v)` ; $A \cdot X$ → `np.matmul(A,X)` ; $\|v\|$ → `np.linalg.norm(v)` ; $A^t$ → `np.transpose(A)` ou `A.T`.
4. Somme sur un intervalle → initialiser `res = 0` **avant** la boucle, `res += ...`.
5. Tester sur l'exemple de l'énoncé, vérifier avec une fonction de librairie (`np.linalg.solve`, `scipy.*`).

### Checklist de fin d'exam (d'après les consignes des annales)
- [ ] Chaque question a une réponse dans le notebook, même `voir sur feuille`
- [ ] Réponses **rédigées** avec vocabulaire précis (pas juste « c'est bien »)
- [ ] Le notebook s'exécute de bout en bout **après redémarrage du kernel** (imports en premier, fonctions définies avant usage)
- [ ] Les verifications (`np.linalg.solve`, `allclose`) sont présentes quand demandées

## Q&R d'entraînement

**Q — Quelle est la différence entre une méthode directe et une méthode indirecte ?** *(annale 2025)*
> Une méthode directe produit la solution exacte (aux erreurs d'arrondi près) en un nombre fini et connu d'opérations. Une méthode indirecte construit une suite de solutions approchées qui tend vers la solution ; on l'arrête sur un critère de précision, sans connaître à l'avance le nombre d'itérations.

**Q — Pourquoi ajoute-t-on un nombre maximal d'itérations dans une méthode itérative ?**
> Pour éviter une boucle infinie si la méthode ne converge pas (matrice non adaptée, mauvais point de départ, fonction non contractante, etc.).

**Q — On vous donne une formule d'approximation d'intégrale valable sur un sous-intervalle $[x_{i-1}, x_i]$. Comment obtenir l'approximation sur $[a,b]$ ?**
> On découpe $[a,b]$ en $n$ sous-intervalles (points `np.linspace(a,b,n+1)` ou `n` selon l'énoncé), on applique la formule sur chacun et on somme les contributions.

**Q — Comment mesurer/afficher l'erreur d'une méthode en fonction d'un paramètre $n$ ?**
> Calculer `abs(valeur_exacte - valeur_approchee)` pour plusieurs $n$, stocker dans une liste, tracer avec `plt.plot` (ou `plt.loglog`/`semilogy` pour voir l'ordre de convergence).
