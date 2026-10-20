# Questions de cours — Intégration numérique

## Fiche de synthèse

### Principe commun
Découper $[a,b]$ en sous-intervalles de pas $h=\frac{b-a}{n}$, remplacer $f$ par un polynôme d'interpolation sur chacun, sommer les contributions. L'énoncé donne généralement la formule sur **un** sous-intervalle $[x_{i-1}, x_i]$ → la programmer puis boucler.

### Les méthodes
| Méthode | Formule locale | Interpolation | Degré d'exactitude | Ordre erreur |
|---|---|---|---|---|
| Rectangle gauche/droit | $h\,f(x_i)$ / $h\,f(x_{i+1})$ | constante | 0 | $O(h)$ |
| Point milieu | $h\,f(\frac{x_i+x_{i+1}}{2})$ | constante | 1 | $O(h^2)$ |
| Trapèzes | $\frac{h}{2}(f(x_i)+f(x_{i+1}))$ | degré 1 | 1 | $O(h^2)$ |
| Simpson | $\frac{h}{6}(f(x_i)+4f(m)+f(x_{i+1}))$ | degré 2 | 3 | $O(h^4)$ |
| Trapèzes corrigés | $\frac{h}{2}(f_i+f_{i-1}) + \frac{h^2}{12}(f'_{i-1}-f'_i)$ | Hermite (deg. 3) | 3 | $O(h^4)$ |
| Gauss-Legendre 2 pts | points $\pm1/\sqrt3$ | — | 3 | — |

**Degré d'exactitude** : degré maximal des polynômes intégrés **exactement** par la méthode.

### Pièges fréquents
- Convention $n$ = nombre de **points** ou d'**intervalles** selon l'énoncé (lire la signature : `np.linspace(a,b,n)` donne $n$ points = $n-1$ intervalles).
- Simpson exige un nombre d'intervalles **pair**.
- Les trapèzes corrigés nécessitent $f'$.

## Q&R d'entraînement

**Q — Calculer manuellement $\int_0^2 (3x^2+4)\,dx$.** *(annale 2024)*
> $\int_0^2 (3x^2+4)\,dx = [x^3 + 4x]_0^2 = 8 + 8 = 16$. On utilise ensuite cette valeur exacte comme référence pour calculer l'erreur des méthodes numériques.

**Q — La méthode des trapèzes corrigés nécessite une donnée supplémentaire par rapport aux trapèzes classiques. Laquelle et pourquoi ?** *(annale 2024)*
> Elle exige la **dérivée** $f'$ de la fonction : sur chaque intervalle, le polynôme d'interpolation (de degré 3) est contraint par les valeurs de $f$ **et** de $f'$ aux deux bornes (conditions de type Hermite), ce qui ajoute le terme correctif $\frac{h^2}{12}(f'(x_{i-1})-f'(x_i))$.

**Q — Comment obtenir l'approximation d'une intégrale sur $[a,b]$ à partir d'une formule valable sur un sous-intervalle ?**
> On découpe $[a,b]$ en sous-intervalles contigus $[x_{i-1},x_i]$ (points régulièrement espacés de pas $h$), on applique la formule donnée sur chaque sous-intervalle et on somme toutes les contributions.

**Q — Comment évolue l'erreur des méthodes d'intégration quand $n$ augmente ?**
> Elle décroît comme une puissance de $h = (b-a)/n$ : l'ordre de la méthode est l'exposant ($h$ pour les rectangles, $h^2$ trapèzes/milieu, $h^4$ Simpson/trapèzes corrigés). En échelle log-log, la courbe d'erreur est une droite dont la pente est cet ordre.

**Q — Pourquoi Simpson est-elle plus précise que les trapèzes pour un même $n$ ?**
> Simpson interpole $f$ par des paraboles (degré 2) au lieu de segments de droite (degré 1) : degré d'exactitude 3 contre 1, erreur en $O(h^4)$ contre $O(h^2)$.

**Q — Quelle est l'idée générale des formules de Newton-Cotes ?**
> Remplacer $f$ par son polynôme d'interpolation en $k+1$ points **équirépartis** et l'intégrer exactement : poids fixes et symétriques. Trapèzes = NC à 2 points, Simpson = NC à 3 points, Simpson 3/8 = 4 points, Boole = 5 points. Le degré d'exactitude gagne un niveau quand $k$ est pair.

**Q — En quoi les formules de Gauss-Legendre sont-elles supérieures à Newton-Cotes ?**
> Les points ne sont plus équirépartis mais sont les **racines du polynôme de Legendre** de degré $n$ : avec seulement $n$ points on intégre exactement les polynômes de degré $\le 2n-1$ (2 points → degré 3 comme Simpson). En numpy : `np.polynomial.legendre.leggauss(n)` sur $[-1,1]$ + changement de variable $x = \frac{a+b}{2} + \frac{b-a}{2}t$.

**Q — Principe et limites de l'intégration par Monte-Carlo ?**
> On tire $N$ points uniformes dans $[a,b]$ et $\int_a^b f \approx (b-a)\,\overline{f}$. L'erreur décroît en $O(1/\sqrt{N})$ — lent en 1D (moins bon que Simpson), mais cette vitesse **ne dépend pas de la dimension**, d'où son intérêt en grandes dimensions.
