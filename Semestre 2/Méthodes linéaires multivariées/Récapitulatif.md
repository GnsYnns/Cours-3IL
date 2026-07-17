# Méthodes linéaires multivariées

Cette matière étudie la régression linéaire simple et multiple, la qualité des modèles et les tests statistiques associés.

## Régression linéaire

- Modèle simple `y = ax + b + ε` et modèle multiple `Y = Xβ + ε`.
- Estimation par moindres carrés : minimiser la somme des carrés des résidus.
- En écriture matricielle, l’estimateur usuel est `β̂ = (XᵀX)⁻¹XᵀY` lorsque l’inverse existe.
- Un changement de variables peut linéariser certains modèles exponentiels ou polynomiaux.
- Les résidus mesurent l’écart entre observations et prédictions.

## Qualité du modèle

- Le coefficient de corrélation mesure l’intensité d’une liaison linéaire entre deux variables.
- Le coefficient de détermination `R²` mesure la part de variabilité expliquée par le modèle.
- Un `R²` élevé ne prouve ni causalité ni validité du modèle.
- Examiner graphiquement les résidus pour repérer non-linéarité, hétéroscédasticité et valeurs influentes.
- Éviter l’extrapolation loin du domaine observé sans justification.

## Lois et tests étudiés

- La loi normale et le théorème central limite fondent de nombreuses procédures d’inférence.
- Le test du `χ²` traite notamment l’adéquation, l’indépendance ou les variances.
- La loi de Student s’utilise pour une moyenne ou un coefficient lorsque la variance est estimée.
- Statistique de Student : `t = (X̄-μ)/(s/√n)` pour tester une moyenne.
- Les intervalles de confiance des coefficients évaluent leur précision et leur significativité.
- La loi de Fisher-Snedecor, rapport de deux variables de type `χ²`, permet de comparer des variances ou des modèles.

## Régression multivariée

- Construire correctement la matrice de conception `X`, y compris la colonne constante.
- Interpréter un coefficient toutes choses égales par ailleurs.
- Détecter les variables redondantes ou fortement corrélées.
- Comparer des modèles d’ordres différents sans choisir automatiquement le plus complexe.
- Tester si le modèle apporte une amélioration significative par rapport à un modèle de référence.

## Applications des TP

- Estimer le coefficient de frottement d’un véhicule par linéarisation.
- Étudier l’effet du bruit gaussien et de l’hétéroscédasticité sur une régression.
- Estimer l’altitude d’un drone à partir de plusieurs coordonnées.
- Utiliser Student pour contrôler une moyenne et la fiabilité des paramètres.
- Comparer des modèles de concentration d’ozone avec Fisher et tracer un prolongement.

## Points à maîtriser

- Vérifier les hypothèses avant d’interpréter un test.
- Donner estimation, incertitude, statistique de test, seuil et conclusion.
- Distinguer qualité d’ajustement, significativité et capacité prédictive.
- Toujours confronter les indicateurs numériques aux graphiques des données et résidus.
