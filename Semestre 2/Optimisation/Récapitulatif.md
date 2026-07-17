# Optimisation

Cette matière présente la modélisation d’un problème d’optimisation, les méthodes de descente avec ou sans contraintes et les heuristiques pour les problèmes difficiles.

## Formalisation d’un problème

- Définir les variables de décision, la fonction objectif et les contraintes.
- Distinguer minimisation et maximisation, domaine continu ou discret, problème contraint ou non contraint.
- Identifier solutions admissibles, optimum local et optimum global.
- Étudier convexité et régularité pour savoir quelles garanties sont possibles.
- Normaliser ou mettre à l’échelle les variables lorsque leurs ordres de grandeur diffèrent fortement.

## Optimisation non contrainte

- En dimension 1, rechercher les points critiques avec la dérivée et étudier leur nature.
- En dimension `n`, le gradient rassemble les dérivées partielles.
- Une condition nécessaire d’optimalité intérieure est `∇f(x*) = 0`.
- La Hessienne aide à distinguer minimum, maximum et point selle.
- Une fonction convexe transforme tout minimum local en minimum global.

## Méthodes de descente

- Mise à jour de gradient : `x_{k+1} = x_k - η∇f(x_k)`.
- Le pas `η` doit équilibrer vitesse de convergence et stabilité.
- Le gradient stochastique estime la direction à partir d’un sous-ensemble de données.
- Le momentum accumule une direction pour réduire les oscillations et accélérer la progression.
- Les méthodes du second ordre utilisent la courbure, mais coûtent davantage en calcul et mémoire.
- Critères d’arrêt possibles : petit gradient, faible variation de l’objectif ou nombre maximal d’itérations.

## Optimisation sous contraintes

- Contraintes d’égalité et multiplicateurs de Lagrange.
- Contraintes d’inégalité et conditions d’optimalité associées.
- Traitement simultané de contraintes mixtes.
- Méthodes de pénalisation transformant les violations en coût ajouté à l’objectif.
- Toujours contrôler l’admissibilité de la solution obtenue.

## Méthodes heuristiques

- Une heuristique cherche une bonne solution sans garantir l’optimum global.
- Algorithme glouton : choisir à chaque étape la meilleure option locale.
- Algorithme génétique : population, évaluation, sélection, croisement, mutation et élitisme.
- Recuit simulé : accepter parfois une dégradation selon une température décroissante pour sortir d’un minimum local.
- Colonies de fourmis : renforcer progressivement les chemins prometteurs à l’aide de phéromones artificielles.

## Application au voyageur de commerce

- Une tournée visite chaque ville une fois et revient au point de départ.
- La fonction de coût est la somme des distances de tous les segments, retour compris.
- Comparer une solution gloutonne, un algorithme génétique et un recuit simulé.
- Étudier sensibilité au point de départ, taille de population, taux de mutation et refroidissement.

## Points à maîtriser

- Justifier le choix de la méthode à partir de la structure du problème.
- Tracer l’évolution de la fonction objectif et vérifier la convergence.
- Comparer les méthodes avec les mêmes données, budget de calcul et plusieurs exécutions.
- Ne pas confondre meilleure solution observée et optimum prouvé.
