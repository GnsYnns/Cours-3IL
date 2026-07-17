# Réseaux de neurones

Cette matière présente l’apprentissage supervisé, du perceptron aux réseaux convolutifs, avec entraînement et évaluation sous Keras.

## Préparation des données

- Séparer données d’entraînement, de validation et de test pour mesurer la généralisation.
- Normaliser les variables afin de stabiliser et accélérer l’apprentissage.
- Pour une image codée sur 8 bits, diviser les pixels par 255 les ramène dans `[0,1]`.
- Encoder les classes selon la sortie attendue : vecteur one-hot pour plusieurs classes, valeur binaire pour deux classes.
- Mélanger les données et conserver des proportions de classes représentatives.

## Perceptron

- Calcul d’une combinaison pondérée `z = w·x + b`, suivie d’une fonction d’activation.
- La prédiction dépend des poids `w` et du biais `b`.
- L’apprentissage ajuste les paramètres à partir de l’erreur de prédiction.
- Le taux d’apprentissage contrôle l’amplitude des corrections.
- Un perceptron simple ne sépare que des classes linéairement séparables.

## Réseaux multicouches

- Les couches cachées et activations non linéaires permettent de modéliser des frontières complexes.
- La propagation avant produit la prédiction.
- La fonction de perte quantifie l’écart à la cible.
- La rétropropagation calcule les gradients de la perte par rapport aux paramètres.
- L’optimiseur met ensuite à jour poids et biais.
- Surveiller perte et précision sur entraînement et validation pour détecter le surapprentissage.

## Réseaux denses et MNIST

- Une couche `Flatten` transforme l’image en vecteur avant les couches denses.
- La couche de sortie possède un neurone par classe pour la reconnaissance de chiffres.
- Le nombre de paramètres d’une couche dense vaut `entrées × neurones + neurones`.
- Comparer temps d’apprentissage, nombre de paramètres et qualité sur données de test.

## Réseaux convolutifs

- Une convolution apprend des filtres locaux réutilisés sur toute l’image.
- Le pooling réduit les dimensions et rend la représentation plus robuste aux petites translations.
- Architecture type : convolution, pooling, aplatissement, couche dense, sortie.
- ReLU introduit la non-linéarité ; la sigmoïde convient à une sortie binaire.
- Le dropout désactive aléatoirement des neurones pendant l’apprentissage pour limiter le surapprentissage.

## Classification chats/chiens

- Utiliser des générateurs d’images pour charger les données par lots.
- La data augmentation crée des variantes par rotation, translation, zoom ou symétrie.
- Conserver seulement le redimensionnement pour les données de validation.
- Enregistrer le modèle et tester des images extérieures au jeu d’apprentissage.
- Le transfer learning réutilise les représentations d’un réseau préentraîné puis remplace sa tête de classification.

## Points à maîtriser

- Choisir activation, perte et métrique selon le problème.
- Calculer les dimensions et le nombre de paramètres après chaque couche.
- Distinguer erreur d’entraînement, capacité de généralisation et surapprentissage.
- Comparer les modèles sur un jeu de test jamais utilisé pour les ajustements.
