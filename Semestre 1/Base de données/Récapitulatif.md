# Base de données

Cette matière présente le modèle relationnel et le langage SQL, depuis la définition d’un schéma jusqu’aux traitements avancés dans un SGBDR.

## Modèle relationnel

- Une **relation** correspond à une table, un **tuple** à une ligne et un **attribut** à une colonne.
- La **clé primaire** identifie chaque tuple de manière unique ; elle est unique, non nulle et peut être composée.
- Les **clés étrangères** relient les tables et assurent l’intégrité référentielle.
- Le SGBDR fournit une indépendance entre l’organisation logique des données et leur stockage physique.
- Les vues, index et contraintes complètent le schéma relationnel.

## Langage SQL

- **DDL** : `CREATE`, `ALTER` et `DROP` définissent ou modifient les objets de la base.
- **DML** : `SELECT`, `INSERT`, `UPDATE` et `DELETE` consultent ou modifient les données.
- **DCL** : `GRANT` et `REVOKE` administrent les droits d’accès.
- Les contraintes importantes sont `PRIMARY KEY`, `FOREIGN KEY`, `UNIQUE`, `NOT NULL`, `CHECK` et `DEFAULT`.
- Une requête de sélection peut combiner `WHERE`, `GROUP BY`, `HAVING`, `ORDER BY`, `DISTINCT` et les agrégats `COUNT`, `SUM`, `AVG`, `MIN`, `MAX`.
- Les jointures rapprochent les lignes de plusieurs tables grâce aux relations entre clés.

## Requêtes et objets avancés

- Les sous-requêtes peuvent être scalaires, tabulaires ou corrélées ; elles utilisent notamment `IN`, `EXISTS`, `ANY` et `ALL`.
- Une **vue** enregistre une requête et simplifie l’accès ou la sécurisation des données ; `WITH CHECK OPTION` contrôle les modifications faites à travers elle.
- Les séquences et colonnes d’identité produisent des identifiants automatiquement.
- Les curseurs parcourent un résultat ligne par ligne selon le cycle `DECLARE`, `OPEN`, `FETCH`, `CLOSE`, `DEALLOCATE`, mais sont généralement moins efficaces qu’un traitement ensembliste.
- Le SQL procédural ajoute variables, conditions, boucles, procédures et fonctions.

## Transactions

- Une transaction regroupe plusieurs opérations en une unité cohérente.
- `BEGIN TRAN`, `COMMIT` et `ROLLBACK` permettent respectivement de démarrer, valider ou annuler une transaction.
- Les propriétés **ACID** garantissent atomicité, cohérence, isolation et durabilité.
- Toute violation d’une contrainte doit empêcher la validation d’un état incohérent.

## Points à maîtriser

- Savoir transformer un besoin en tables, clés et contraintes.
- Écrire une requête avec jointure, regroupement et filtrage d’agrégats.
- Distinguer `WHERE` de `HAVING` et `DELETE` de `TRUNCATE`.
- Choisir entre requête simple, sous-requête et vue.
- Sécuriser une suite de modifications avec une transaction.
