# Questions de cours — Équations non linéaires

## Fiche de synthèse

### Théorème des valeurs intermédiaires (TVI)
Si $f$ est **continue** sur $[a,b]$ et $f(a)\cdot f(b) < 0$ (signes opposés), alors il existe au moins un $c \in\, ]a,b[$ tel que $f(c) = 0$. C'est l'outil standard pour **justifier l'existence** d'un zéro et le choix de l'intervalle de recherche. Pour l'unicité : montrer $f$ strictement monotone (signe de $f'$).

### Les méthodes en une phrase
| Méthode | Itération | Convergence | Prérequis |
|---|---|---|---|
| Dichotomie | couper $[a,b]$ en 2, garder le côté où le signe change | linéaire, erreur $\le \frac{b-a}{2^k}$ | $f$ continue, $f(a)f(b)<0$ |
| Regula falsi | remplacer le milieu par l'intersection de la corde | linéaire à superlinéaire | idem |
| Sécante | $x_{n+1} = x_n - f(x_n)\frac{x_n - x_{n-1}}{f(x_n)-f(x_{n-1})}$ | ordre $\approx 1{,}62$ | 2 points de départ |
| Newton | $x_{n+1} = x_n - f(x_n)/f'(x_n)$ | quadratique | $f'$ connue, $f'\ne0$ |
| Point fixe | $x_{n+1} = g(x_n)$ avec $f(x)=0 \iff x=g(x)$ | linéaire | $\|g'\|<1$ au voisinage |

### Choix de $g$ pour le point fixe
- Isoler $x$ dans l'équation ($x - e^{-x}=0 \Rightarrow g(x)=e^{-x}$)
- Relaxation : $g(x) = x - \lambda f(x)$, choisir $\lambda$ pour que $|1-\lambda f'(x^*)|<1$
- La méthode de Newton est un cas particulier : $g(x) = x - f(x)/f'(x)$, et $g'(x^*)=0$ d'où sa convergence quadratique.
- **Attention** : le même $f$ peut nécessiter des $g$ différents selon la racine visée (sensibilité au choix de $g$ et de $x_0$).

## Q&R d'entraînement

**Q — Montrez que $f(x) = x - e^{-x}$ admet un zéro sur $[0,1]$.** *(rédaction type TP03)*
> $f$ est continue sur $[0,1]$ comme somme de fonctions continues. $f(0) = -1 < 0$ et $f(1) = 1 - e^{-1} \approx 0{,}63 > 0$. Par le théorème des valeurs intermédiaires, il existe $c \in\, ]0,1[$ tel que $f(c)=0$. De plus $f'(x) = 1 + e^{-x} > 0$ donc $f$ est strictement croissante : ce zéro est unique.

**Q — Pourquoi la dichotomie nécessite-t-elle un intervalle $[a,b]$ vérifiant $f(a)f(b)<0$ ?**
> Le principe repose sur le TVI : le changement de signe garantit la présence d'un zéro dans l'intervalle. À chaque itération on conserve le sous-intervalle où le signe change, donc où le zéro se trouve toujours — c'est ce qui rend la convergence **certaine**.

**Q — Quels sont les avantages et inconvénients respectifs de la dichotomie et de Newton ?**
> Dichotomie : convergence garantie dès que $f(a)f(b)<0$, aucune dérivée requise, mais lente (erreur divisée par 2 à chaque pas). Newton : très rapide (convergence quadratique) mais exige $f'$, peut diverger si $x_0$ est mal choisi, et échoue si $f'(x_n)=0$.

**Q — Pourquoi la méthode de Newton converge-t-elle plus vite que la dichotomie ?**
> Newton utilise l'information de la tangente (la dérivée) pour extrapoler directement le zéro : l'erreur est élevée au carré à chaque itération (ordre 2), alors que la dichotomie ne fait que diviser l'intervalle par 2 (ordre 1).

**Q — À quelle condition la méthode du point fixe $x_{n+1}=g(x_n)$ converge-t-elle ?**
> Il faut que $g$ soit contractante au voisinage du point fixe $x^*$ : $|g'(x)| < 1$. Plus $|g'(x^*)|$ est petit, plus la convergence est rapide ; si $|g'(x^*)| > 1$ la méthode diverge.

**Q — On cherche le zéro de $f(x)=x^2-2$ par point fixe. Proposez un $g$ et justifiez.**
> $g(x) = \frac{1}{2}\left(x + \frac{2}{x}\right)$ (Newton pour $x^2-2=0$) : $g'(\sqrt{2}) = 0 < 1$, convergence quadratique. Ou $g(x) = x - \frac{x^2-2}{4}$ : $g'(\sqrt{2}) = 1 - \frac{\sqrt{2}}{2} \approx 0{,}29 < 1$, convergence linéaire.

**Q — Que faire si une fonction admet plusieurs zéros ?**
> Étudier graphiquement la fonction pour isoler chaque zéro dans un intervalle distinct, puis appliquer la méthode séparément sur chacun (ex. $x^2-2$ : $[-2,0]$ et $[0,2]$).

**Q — En quoi consiste l'accélération de Steffensen (Aitken) ?**
> On accélère une suite à convergence linéaire (typiquement un point fixe lent) par $\hat{x} = x_n - \frac{(x_{n+1}-x_n)^2}{x_{n+2}-2x_{n+1}+x_n}$. En pratique : 3 itérés du point fixe puis une extrapolation, qu'on réinjecte — la convergence devient quadratique (ex. : 4 itérations au lieu de 38).

**Q — Comment généralise-t-on Newton à un système non linéaire $F(X) = 0$, $F : \mathbb{R}^n \to \mathbb{R}^n$ ?**
> La dérivée devient la matrice **jacobienne** $J_F(X)$ : on résout à chaque itération le système linéaire $J_F(X_k)\,\Delta = -F(X_k)$ puis $X_{k+1} = X_k + \Delta$. On ne calcule jamais $J^{-1}$ : on résout avec `np.linalg.solve`. Référence : `scipy.optimize.fsolve`.
