# Questions de cours — Équations différentielles (hors programme, au cas où)

## Fiche de synthèse

### Problème de Cauchy
$y'(t) = f(t, y(t))$, $y(t_0) = y_0$. On discrétise : $t_i = t_0 + ih$, $h = \frac{t_f - t_0}{n}$, et on construit des approximations $y_i \approx y(t_i)$.

### Schémas classiques
| Méthode | Schéma | Évaluations de $f$ / pas | Ordre global |
|---|---|---|---|
| Euler explicite | $y_{i+1} = y_i + h f(t_i,y_i)$ | 1 | 1 |
| Point milieu | $y_i + h f(t_i+\frac h2,\ y_i + \frac h2 f(t_i,y_i))$ | 2 | 2 |
| Heun | $y_i + \frac h2(k_1+k_2)$ | 2 | 2 |
| RK4 | $y_i + \frac h6(k_1+2k_2+2k_3+k_4)$ | 4 | 4 |

- **Explicite** : $y_{i+1}$ s'exprime uniquement avec des valeurs connues.
- **Implicite** (ex. Euler implicite $y_{i+1} = y_i + h f(t_{i+1}, y_{i+1})$) : nécessite de résoudre une équation à chaque pas (point fixe, Newton) — plus stable, plus coûteux.
- **Ordre** $p$ : erreur globale en $O(h^p)$ ; se lit en pente sur une courbe log-log erreur vs $h$ (ou $n$).

## Q&R d'entraînement

**Q — Quelle est l'idée générale des méthodes à un pas (Euler, Runge-Kutta) ?**
> Approcher $y(t_{i+1})$ à partir de $y(t_i)$ en estimant la pente de la solution sur le pas $h$, à partir d'évaluations de $f(t,y)$ — le problème continu devient une récurrence.

**Q — Différence entre schéma explicite et implicite ?**
> Explicite : $y_{i+1}$ est donné par une formule directe utilisant les valeurs déjà calculées. Implicite : $y_{i+1}$ apparaît dans le membre de droite — il faut résoudre une équation (souvent non linéaire) à chaque pas, ce qui coûte plus cher mais stabilise le schéma pour les équations raides.

**Q — Pourquoi RK4 est-il plus précis qu'Euler à pas égal ?**
> RK4 moyenne 4 évaluations de pente sur le pas (début, deux estimations au milieu, fin), ce qui annule les termes d'erreur jusqu'à l'ordre 4 ($O(h^4)$) là où Euler ne garde que le terme d'ordre 1 ($O(h)$).

**Q — Quel est l'effet de réduire le pas $h$ ?**
> L'erreur globale diminue comme $h^p$ ($p$ = ordre du schéma), au prix de plus d'évaluations de $f$ — compromis précision / temps de calcul.

**Q — Qu'est-ce qu'un schéma multi-pas (ex. Adams-Bashforth) et quel est le piège d'implémentation ?**
> Au lieu de n'utiliser que $y_i$, il combine les pentes des pas **précédents** : AB2 : $y_{i+1} = y_i + \frac{h}{2}(3f_i - f_{i-1})$ — même ordre que Heun mais sans évaluation de pente supplémentaire. Piège : le premier pas n'a pas de $f_{-1}$ → il faut l'**amorcer** avec un schéma à un pas (Euler, RK4).
