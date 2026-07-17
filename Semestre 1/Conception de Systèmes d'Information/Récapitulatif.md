# Conception de Systèmes d’Information

Cette matière présente une démarche cohérente de conception d’un système d’information à l’aide des principaux diagrammes UML et de règles d’architecture.

## Démarche de modélisation

1. Extraire les besoins et règles métier du cahier des charges.
2. Définir les composants et les grandes briques logicielles.
3. Identifier les acteurs et cas d’utilisation.
4. Décrire les interactions par des séquences et consolider le modèle de classes.
5. Représenter des configurations concrètes avec les diagrammes d’objets.
6. Décrire les cycles de vie avec les diagrammes d’états-transitions.
7. Vérifier la cohérence entre tous les modèles.

## Cas d’utilisation

- Délimitent le système et montrent les services rendus aux acteurs primaires ou secondaires.
- `include` représente un comportement obligatoirement réutilisé.
- `extend` ajoute un comportement optionnel sous condition.
- La généralisation représente la spécialisation d’un acteur ou d’un cas.
- Un cas d’utilisation décrit un objectif métier, pas une interface graphique ni une solution technique.

## Diagrammes de classes et d’objets

- Une classe précise ses attributs, opérations, types et visibilités : `+` public, `-` privé, `#` protégé.
- Les associations portent des rôles, une navigabilité et des multiplicités comme `1`, `0..1` ou `0..*`.
- L’agrégation exprime un lien partie-tout faible ; la composition lie le cycle de vie des parties au composite.
- La généralisation modélise l’héritage et la relation « est un ».
- Une classe-association porte les attributs d’une relation, notamment dans une association plusieurs-à-plusieurs.
- Le diagramme d’objets est une photographie d’instances et de liens à un instant donné.

## Modèles dynamiques

- Le diagramme de séquence ordonne les messages échangés entre lignes de vie.
- Un message synchrone attend une réponse ; un message asynchrone ne bloque pas l’émetteur.
- Les fragments `alt`, `opt` et `loop` représentent respectivement alternative, option et répétition.
- Le diagramme d’états-transitions décrit le cycle de vie d’une instance.
- Une transition suit la forme `événement [garde] / action`.
- Le diagramme d’activités décrit un processus, avec décisions, parallélisme et couloirs de responsabilité.

## Composants et stabilité

- Une interface fournie indique ce qu’un composant offre ; une interface requise ce dont il dépend.
- Le couplage sortant `CS` compte les dépendances émises et le couplage entrant `CE` les dépendances reçues.
- L’instabilité se calcule par `I = CS / (CS + CE)`.
- `I = 0` caractérise un composant très stable et `I = 1` un composant très instable.
- Un composant devrait dépendre de composants au moins aussi stables que lui.

## Contrôles de cohérence

- Tout message reçu dans une séquence doit correspondre à une opération de la classe destinataire.
- Les événements d’une séquence doivent être compatibles avec les transitions d’état.
- Les multiplicités du diagramme de classes doivent être respectées par les objets représentés.
- Les responsabilités des activités doivent correspondre aux acteurs ou composants concernés.
