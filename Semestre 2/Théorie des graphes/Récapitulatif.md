# Théorie des graphes

Cette matière étudie la représentation des graphes, leurs propriétés et les principaux algorithmes de parcours, d’optimisation et d’ordonnancement.

## Vocabulaire et représentation

- Un graphe `G = (S, A)` contient un ensemble de sommets et un ensemble d’arêtes ou d’arcs.
- Un graphe peut être orienté, non orienté, pondéré, simple ou multigraphe.
- Le degré compte les arêtes incidentes ; dans un graphe orienté, distinguer degré entrant et sortant.
- Le lemme des poignées de main donne `Σ d(v) = 2|A|` pour un graphe non orienté.
- Représentations usuelles : matrice d’adjacence, matrice d’incidence et liste d’adjacence.
- Une chaîne relie une suite de sommets ; un cycle revient à son point de départ.

## Propriétés structurelles

- Connexité et composantes connexes dans un graphe non orienté.
- Forte connexité dans un graphe orienté.
- Distance, excentricité, rayon, diamètre et centre d’un graphe.
- Arbres, forêts et arbres couvrants.
- Les représentations matricielles permettent également une lecture spectrale de certaines propriétés.

## Parcours

- Le parcours en largeur **BFS** utilise une file et explore par niveaux.
- Le parcours en profondeur **DFS** utilise une pile ou la récursion.
- BFS trouve les plus courts chemins en nombre d’arêtes dans un graphe non pondéré.
- DFS aide à détecter cycles, composantes et structure d’arbre.
- Toujours fixer une règle de départage, par exemple l’ordre alphabétique, pour obtenir un parcours reproductible.

## Arbres couvrants et chemins optimaux

- Un arbre couvrant relie tous les sommets sans cycle.
- Un arbre couvrant minimal minimise la somme de ses poids.
- Dijkstra calcule les plus courts chemins depuis une source lorsque les poids sont non négatifs.
- Bellman-Ford accepte des poids négatifs et peut détecter un cycle de poids négatif.
- Vérifier conditions d’application, initialisation, mise à jour des distances et reconstruction des prédécesseurs.

## Ordonnancement

- Un graphe PERT représente les dépendances entre tâches.
- Calculer niveaux, dates au plus tôt et dates au plus tard.
- La marge mesure le retard possible sans décaler le projet.
- Le chemin critique regroupe les tâches de marge nulle et détermine la durée minimale du projet.

## NetworkX

- `Graph` pour un graphe non orienté et `DiGraph` pour un graphe orienté.
- Ajouter sommets, arêtes, poids et attributs puis personnaliser leur représentation avec Matplotlib.
- Calculer degrés, voisins, centralités et composantes.
- Résoudre un labyrinthe en représentant chaque case accessible par un sommet.
- Implémenter puis comparer BFS, DFS, arbre couvrant minimal et Dijkstra.

## Points à maîtriser

- Passer sans erreur d’un dessin à une matrice ou une liste d’adjacence.
- Exécuter les algorithmes étape par étape dans un tableau.
- Justifier le choix de l’algorithme selon orientation et poids.
- Vérifier le résultat par ses invariants : connexité, absence de cycle, coût total ou cohérence des distances.
