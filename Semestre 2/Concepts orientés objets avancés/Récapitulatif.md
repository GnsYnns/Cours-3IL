# Concepts orientés objets avancés

Cette matière approfondit la modélisation et l’implémentation orientées objet en Java à travers une application de gestion de rendez-vous médicaux et des exercices progressifs.

## Classes et encapsulation

- Une classe regroupe état et comportements ; un objet est une instance construite à partir de cette classe.
- Les attributs sont privés et accessibles par des méthodes lorsque cela est nécessaire.
- Les constructeurs établissent un objet dans un état valide.
- Les méthodes d’affichage, d’accès et de modification doivent respecter les responsabilités de la classe.
- Les types Java de date et d’heure comme `LocalDate` et `LocalTime` modélisent les informations temporelles.

## Associations entre objets

- Association unidirectionnelle lorsqu’un seul objet connaît l’autre, par exemple un médecin possédant une adresse.
- Association bidirectionnelle lorsque les deux objets doivent se retrouver mutuellement.
- Les multiplicités déterminent si une référence simple, un tableau ou une collection est nécessaire.
- Un créneau associe une heure de début, une durée et un médecin.
- Un rendez-vous relie patient, médecin et créneau tout en respectant les règles métier.
- Maintenir les deux extrémités d’une association bidirectionnelle lors de toute modification.

## Héritage et polymorphisme

- Une sous-classe spécialise une classe plus générale et hérite de ses membres accessibles.
- La redéfinition adapte le comportement d’une méthode au type réel de l’objet.
- Le polymorphisme permet de manipuler plusieurs spécialisations à travers un type commun.
- Une classe abstraite factorise un état ou un comportement sans être instanciée directement.
- Une interface définit un contrat que plusieurs classes peuvent implémenter.

## Collections, exceptions et généricité

- Choisir une collection selon les besoins d’ordre, d’unicité et d’accès.
- Les types génériques renforcent la sûreté en évitant des conversions non contrôlées.
- Les exceptions distinguent un fonctionnement normal d’une situation d’erreur.
- Valider les données métier et produire des messages d’erreur explicites.

## Qualité de conception

- Une classe doit avoir une responsabilité principale et une interface réduite.
- Éviter la duplication en factorisant les comportements communs.
- Préférer la composition lorsque la relation n’est pas réellement une spécialisation.
- Tester les cas nominaux, valeurs limites et situations invalides.
- Les sorties attendues des classes de test constituent un contrat fonctionnel à respecter sans modifier les tests.

## Points à maîtriser

- Traduire un diagramme de classes en code Java cohérent.
- Choisir correctement navigabilité et multiplicité des associations.
- Expliquer la différence entre surcharge, redéfinition et polymorphisme.
- Garantir la cohérence d’un graphe d’objets lors des ajouts ou suppressions.
