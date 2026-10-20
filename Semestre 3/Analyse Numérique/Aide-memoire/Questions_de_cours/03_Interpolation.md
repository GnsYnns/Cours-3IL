# Questions de cours — Interpolation

## Fiche de synthèse

### Théorème fondamental
Par $n+1$ points d'abscisses **distinctes**, il passe **un et un seul** polynôme de degré $\le n$. Lagrange et Newton donnent le **même** polynôme sous deux écritures différentes.

### Formules
- **Lagrange** : $P_n(x) = \sum_{i=0}^n f(x_i)\,L_i(x)$, $L_i(x) = \prod_{k\ne i}\frac{x-x_k}{x_i-x_k}$
- **Newton** : $P_n(x) = \sum_{i=0}^n f[x_0,\dots,x_i]\prod_{k=0}^{i-1}(x-x_k)$, coefficients = différences divisées (diagonale du tableau)
- **Erreur** : $E_n(x) = f(x) - P_n(x)$ ; on mesure $\max|E_n|$ sur une grille.
- **Tchebychev** : $x_i = \frac{a+b}{2} + \frac{b-a}{2}\cos\left(\frac{(2i-1)\pi}{2n}\right)$, $i=1..n$ — minimise les oscillations de bord.
- **Bernstein** : $B_n(f)(x) = \sum_{k=0}^n \binom nk f(k/n)\,x^k(1-x)^{n-k}$ sur $[0,1]$ — convergence uniforme, mais **pas une interpolation**.
- **Hermite** : impose en plus les valeurs de $f'$ en chaque point (polynôme de degré $\le 2n+1$).
- **Splines** : polynômes de bas degré par morceaux, raccordés avec continuité — robustes face à Runge.

### Phénomène de Runge
Avec des points **équirépartis**, augmenter $n$ peut faire **diverger** l'interpolation près des extrémités (oscillations). Exemple canonique : $f(x) = \frac{1}{1+x^2}$ sur $[-5,5]$. Remèdes : abscisses de Tchebychev, splines, ou diminuer le degré.

### Interpolation vs approximation
- **Interpolation** : passe exactement par les points ($P_n(x_i)=f(x_i)$) ; sensible au bruit ; risque de Runge.
- **Approximation** (moindres carrés) : minimise l'erreur globale sans passer par les points ; adaptée aux données bruitées.

## Q&R d'entraînement

**Q — Calculer $P_2$ de $f(x)=\frac{1}{1+10x^2}$ aux points $x_0=-1, x_1=0, x_2=1$ par Lagrange.** *(annale 2025)*
> $L_0(x) = \frac{x-0}{-1-0}\cdot\frac{x-1}{-1-1} = \frac{x(x-1)}{2}$ ; $L_1(x) = \frac{x+1}{1}\cdot\frac{x-1}{-1} = (x+1)(1-x)$ ; $L_2(x) = \frac{x(x+1)}{2}$.
> $f(x_0)=f(x_2)=\frac{1}{11}$, $f(x_1)=1$, donc $P_2(x) = \frac{1}{11}\frac{x(x-1)}{2} + (x+1)(1-x) + \frac{1}{11}\frac{x(x+1)}{2} = -\frac{10}{11}x^2 + 1$.

**Q — Que pouvez-vous dire de la qualité d'une interpolation ?** *(question récurrente des annales)*
> Points à commenter : le polynôme passe exactement par les points d'interpolation (par construction) ; qualité entre les points dépend du degré (trop faible → approximation grossière) ; aux bords, risque d'oscillations avec beaucoup de points équirépartis (Runge) ; évaluer $E_n=\max|f-P_n|$ sur une grille.

**Q — Pourquoi la formule de Newton est-elle préférée à celle de Lagrange en pratique ?**
> Lagrange coûte $O(n^2)$ par évaluation et **tout est à recalculer** si on ajoute un point. Newton est incrémental (on ajoute un terme) et s'évalue en $O(n)$ par le schéma de Horner. Les deux donnent le même polynôme (unicité).

**Q — Pourquoi les abscisses de Tchebychev améliorent-elles l'interpolation ?** *(annale 2025)*
> Elles concentrent les points vers les extrémités de l'intervalle, là où le polynôme d'interpolation oscille le plus avec des points équirépartis. Elles minimisent le maximum de $|\prod(x-x_i)|$, ce qui borne l'erreur d'interpolation et supprime le phénomène de Runge : la qualité continue de s'améliorer quand $n$ augmente.

**Q — Qu'observe-t-on pour les polynômes de Bernstein quand $n$ augmente ?** *(annale 2025)*
> Théorème : la suite $(B_n(f))$ converge uniformément vers $f$ sur $[0,1]$. Les courbes se rapprochent de $f$ partout, mais ils ne passent pas par les points $f(k/n)$ (ce n'est pas une interpolation).

**Q — Quelle est la différence entre interpolation et approximation ?**
> L'interpolation impose le passage exact par les $n+1$ points (polynôme unique de degré $\le n$). L'approximation (moindres carrés) cherche une fonction simple qui minimise l'écart quadratique global : elle ne passe pas par les points, ce qui la rend robuste aux mesures bruitées.

**Q — Qu'est-ce que le schéma de Neville (Aitken) ?**
> Une évaluation récursive du polynôme d'interpolation : $P_{i,j} = \frac{(x - x_j)\,P_{i,j-1} - (x - x_i)\,P_{i+1,j}}{x_i - x_j}$. On construit une table triangulaire ; le coin supérieur donne $P(x)$. Utile quand on veut la **valeur en un point** sans calculer les coefficients.

**Q — Quel est le lien entre les polynômes de Bernstein et les courbes de Bézier ?**
> Une courbe de Bézier est un Bernstein **vectoriel** : $C(t) = \sum_k P_k\,B_k^{(n)}(t)$, $t \in [0,1]$, où les $P_k$ sont des points de contrôle. La courbe passe par le premier et le dernier point, est contenue dans l'enveloppe convexe des $P_k$, et est tangente aux segments extrêmes.
