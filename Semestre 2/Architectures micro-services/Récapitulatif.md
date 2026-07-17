# Architectures micro-services

Cette matière étudie la conception, la communication, la sécurisation et l’exploitation d’un système distribué composé de services autonomes.

## Principes d’architecture

- Découper le système selon les capacités métier et attribuer une responsabilité claire à chaque service.
- Chaque service possède son cycle de vie et, idéalement, ses propres données.
- Limiter le couplage entre services et accepter une cohérence parfois différée.
- Concevoir des API explicites, versionnées et observables.
- Éviter de reconstruire un monolithe distribué par des appels synchrones trop nombreux.

## Communication et résilience

- Communication synchrone par HTTP/REST lorsque la réponse immédiate est nécessaire.
- Communication asynchrone par événements pour réduire le couplage temporel.
- Prévoir timeouts, retries bornés, circuit breakers et opérations idempotentes.
- Utiliser des identifiants de corrélation pour suivre une requête entre plusieurs services.
- Centraliser métriques, journaux et traces distribuées pour diagnostiquer les incidents.

## Authentification et autorisation

- L’authentification vérifie **qui** appelle ; l’autorisation vérifie **ce qu’il peut faire**.
- Un JWT contient un en-tête, des claims et une signature ; les claims courants sont `sub`, `exp`, `iat` et `iss`.
- HS256 utilise une clé symétrique ; RS256 sépare clé privée de signature et clé publique de vérification.
- OAuth2 traite l’autorisation et OpenID Connect ajoute une couche d’authentification.
- RBAC accorde des droits par rôle, ABAC selon des attributs, et mTLS authentifie mutuellement les services.
- Réduire les risques de fuite ou de rejeu avec HTTPS, expiration courte, rotation des clés et absence de jetons dans les logs.

## Transactions distribuées

- Une transaction ACID globale est difficile à maintenir entre plusieurs bases.
- Le modèle BASE privilégie disponibilité et cohérence éventuelle.
- Une **saga** décompose l’opération métier en transactions locales et actions de compensation.
- L’orchestration utilise un coordinateur central ; la chorégraphie repose sur les événements échangés.
- L’Outbox Pattern garantit la cohérence entre écriture locale et publication d’un événement.
- L’idempotence est indispensable pour rejouer sans danger une étape après un échec.

## API Gateway et infrastructure

- La gateway centralise routage, authentification, terminaison TLS, quotas et limitation de débit.
- Traefik, Kong et Nginx sont des solutions possibles.
- Le modèle BFF adapte l’API aux besoins d’un type de client.
- Un service mesh traite les communications internes, la sécurité mTLS et l’observabilité sans charger le code métier.

## Points à maîtriser

- Choisir entre appel synchrone et événement asynchrone selon le besoin.
- Décrire la compensation d’une saga en cas d’échec partiel.
- Vérifier signature, expiration, émetteur et droits d’un JWT.
- Tester les scénarios de panne, doublon, retard et indisponibilité d’un service.
