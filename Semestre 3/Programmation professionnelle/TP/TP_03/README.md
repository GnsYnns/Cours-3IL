# TP 03 — Bases de données et JavaFX

## Prérequis

- Docker et Docker Compose installés.
- Une session graphique Linux avec `DISPLAY` et `XAUTHORITY` définis.
- L'utilisateur doit pouvoir utiliser Docker.

Si Docker retourne `permission denied`, préfixer les commandes par :

```bash
sg docker -c 'COMMANDE_DOCKER'
```

Par exemple :

```bash
sg docker -c 'docker compose up -d db'
```

## Démarrage de la base de données

À exécuter depuis le dossier du projet :

```bash
docker compose up -d db
docker compose up db-init
```

Le premier service démarre SQL Server. Le second crée la base `BDD_3IL_FILMS`, la table `Films` et la table `Words`, puis insère les données de départ.

## Lancer l'application de gestion des films

```bash
docker compose --profile films up films
```

Une fenêtre JavaFX s'ouvre. Les boutons permettent de naviguer entre les films, créer un film, sauvegarder les modifications et supprimer le film affiché.

Pour lancer l'application en arrière-plan :

```bash
docker compose --profile films up -d films
```

Pour consulter ses journaux :

```bash
docker compose logs -f films
```

## Lancer le jeu du pendu

```bash
docker compose --profile pendu up pendu
```

L'onglet **Jouer** permet de commencer une partie. L'onglet **Dictionnaire** permet d'ajouter ou supprimer des mots.

Pour lancer le pendu en arrière-plan :

```bash
docker compose --profile pendu up -d pendu
```

Pour consulter ses journaux :

```bash
docker compose logs -f pendu
```

## Arrêter les conteneurs

Pour arrêter uniquement l'application affichée au premier plan, utiliser `Ctrl+C`.

Pour arrêter tous les services du projet :

```bash
docker compose down
```

Pour arrêter les services et supprimer les données SQL Server :

```bash
docker compose down -v
```

La prochaine exécution de `db-init` recréera les tables et les données de départ.

## Vérifier l'application dans Docker

Compiler et exécuter les tests dans un conteneur Maven :

```bash
docker run --rm \
  -v "$PWD:/app" \
  -w /app \
  maven:3.9.11-amazoncorretto-21 \
  mvn test
```

Exécuter également les tests d'intégration JDBC après le démarrage de la base :

```bash
docker run --rm \
  --network tp_03_default \
  -e DB_IT=true \
  -e DB_URL='jdbc:sqlserver://db:1433;databaseName=BDD_3IL_FILMS;encrypt=true;trustServerCertificate=true' \
  -e DB_USER=sa \
  -e DB_PASSWORD='Tp03_SQL!2026' \
  -v "$PWD:/app" \
  -w /app \
  maven:3.9.11-amazoncorretto-21 \
  mvn test
```

## Mot de passe SQL Server

Le mot de passe local par défaut est `Tp03_SQL!2026`. Il peut être remplacé avant le premier démarrage :

```bash
export MSSQL_SA_PASSWORD='AutreMotDePasse!'
docker compose up -d db
docker compose up db-init
```
