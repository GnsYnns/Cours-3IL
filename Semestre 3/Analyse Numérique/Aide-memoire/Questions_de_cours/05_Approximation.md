# Questions de cours — Approximation / moindres carrés

## Fiche de synthèse

### Principe
Données : $n$ points $(x_i, y_i)$ + un modèle $f(x,\beta)$ ($\beta$ = vecteur de paramètres). On cherche $\beta$ minimisant la somme des carrés des écarts :
$$S(\beta) = \sum_{i=1}^{n}\big(y_i - f(x_i,\beta)\big)^2$$
Cas simple du CM : $f(x,\beta_0)=\beta_0$ → le minimum est $\beta_0 = \bar y$ (la moyenne).

### Régression linéaire
Modèle $f(x) = ax+b$ : annuler $\frac{\partial S}{\partial a}$ et $\frac{\partial S}{\partial b}$ donne
$$a = \frac{\sum_i (x_i-\bar x)(y_i-\bar y)}{\sum_i (x_i-\bar x)^2}, \qquad b = \bar y - a\bar x$$

### Qualité d'une régression
- **Résidu** $e_i = y_i - \hat y_i$ ; le nuage des résidus doit être centré sur 0 sans structure (sinon le modèle est inadapté).
- **MSE** $= \frac{1}{n}\sum e_i^2$ (erreur quadratique moyenne — problème de régression en ML).
- $SRC = \sum e_i^2$, $SCT = \sum(y_i-\bar y)^2 = SRC + SCE$, $R^2 = \frac{SCE}{SCT} = 1 - \frac{SRC}{SCT}$ ; $R^2\to1$ bon ajustement, $R^2\to0$ pas de corrélation linéaire.

### Moindres carrés polynomiaux
$f(x) = \sum_{k=0}^{n}\beta_k x^k$ → matrice de Vandermonde (« Jacobienne » du TP) $J_{ik} = x_i^k$ ; solution $\beta = ({}^tJ J)^{-1}{}^tJ\,y$ (`np.linalg.lstsq` en pratique).

## Q&R d'entraînement

**Q — Quelle est la différence entre interpolation et approximation ?** *(limite de l'interpolation vue en CM05)*
> L'interpolation construit un polynôme passant **exactement** par tous les points — sans garantie de convergence quand le nombre de points augmente (Runge) et très sensible au bruit. L'approximation minimise une erreur globale : la courbe ne passe pas par les points mais capture la tendance, ce qui convient aux mesures bruitées.

**Q — À quel problème classique de machine learning correspond la régression linéaire, et quelle mesure d'erreur peut-on utiliser ?** *(question TP05)*
> C'est un problème de **régression** (prédire une valeur continue). On peut donc utiliser l'**erreur quadratique moyenne** (MSE).

**Q — Que représente le coefficient de détermination $R^2$ et comment l'interpréter ?**
> $R^2 = SCE/SCT$ mesure la part de la variance des observations expliquée par la régression. Proche de 1 : excellent ajustement ; proche de 0 : absence de corrélation linéaire ; égal à 1 : points parfaitement alignés.

**Q — Qu'indique le graphe des résidus $e_i$ en fonction de $x_i$ ?**
> Si les résidus sont répartis aléatoirement autour de 0, le modèle linéaire capture bien la tendance (le bruit est la seule chose qui reste — son amplitude borne $\epsilon$). Une structure (courbure, tendance) révèle un modèle inadapté.

**Q — Pourquoi le problème des moindres carrés est-il difficile à résoudre analytiquement dans le cas général ?** *(CM05)*
> Minimiser $S(\beta)$ demande d'annuler les dérivées partielles $\partial S/\partial\beta_k$ : on obtient un système de $m$ équations qui n'est linéaire que si le modèle dépend linéairement des paramètres. Dans le cas général (modèle non linéaire), le système n'a pas de solution analytique simple — d'où des méthodes numériques.

**Q — Pourquoi la SRC diminue-t-elle quand le degré $n$ augmente, et quel est le risque ?**
> Plus de paramètres = plus de liberté pour épouser les données : la SRC décroît et s'annule dès que $n \ge$ (nombre de points $-1$) — le modèle interpole alors. Le risque est le **sur-apprentissage** : le polynôme épouse le bruit au lieu de la tendance et généralise mal.

**Q — Comment traiter un modèle non linéaire $y = ae^{bx}$ ou $y = ax^b$ par moindres carrés ?**
> Par **linéarisation** : $y = ae^{bx} \Rightarrow \ln y = \ln a + bx$ → régression linéaire sur $(x_i, \ln y_i)$ ; $y = ax^b \Rightarrow \ln y = \ln a + b\ln x$ → régression sur $(\ln x_i, \ln y_i)$. Attention : on minimise les écarts en $\ln y$, pas en $y$ — le résultat diffère légèrement d'un vrai ajustement non linéaire.

**Q — Comment généraliser les moindres carrés à une base de fonctions quelconques $\phi_k$ ?**
> On cherche $f(x) = \sum_k \beta_k\,\phi_k(x)$ : on construit la matrice $A_{ik} = \phi_k(x_i)$ et on résout les **équations normales** ${}^tAA\,\beta = {}^tA\,Y$ (ou `np.linalg.lstsq`, ou `np.polyfit` pour la base polynomiale $x^k$).
