# Anglais (S6)

Cette matière travaille l’expression orale en anglais à travers une présentation technique consacrée à l’ingénierie logicielle de *League of Legends*.

## Sujet technique étudié

- Présentation de *League of Legends* comme jeu multijoueur compétitif lancé en 2009.
- Trois contraintes majeures : maintenir quinze ans de code historique, sécuriser un environnement hostile et garantir une très faible latence.
- Architecture double : client hors partie fondé sur Chromium et React, moteur de jeu propriétaire en C++ pour les performances.
- Modèle de serveur **autoritaire** : le client transmet les actions, tandis que le serveur calcule positions, collisions et dégâts.
- Cette séparation limite certaines formes de triche en empêchant le client de décider seul de l’état du jeu.

## Sécurité et réseau

- Les scripts d’aimbot, d’esquive automatique ou de vision automatisée menacent l’intégrité compétitive.
- Vanguard utilise un pilote chargé au démarrage et opérant au niveau du noyau ; cette approche améliore la détection mais soulève des questions de confidentialité.
- Le routage Internet standard peut créer du ping et de la perte de paquets.
- Riot Direct s’appuie sur un réseau privé de fibre et une optimisation BGP pour rapprocher les joueurs des serveurs.
- L’objectif annoncé est une réponse inférieure à 20 ms pour les parties compétitives.

## Construire une présentation en anglais

- Introduire le sujet, son contexte et la problématique avant les détails techniques.
- Employer un vocabulaire précis : *legacy code*, *technical debt*, *authoritative server*, *low latency*, *packet loss*, *kernel driver*.
- Associer chaque difficulté à une solution et à son compromis.
- Utiliser des diapositives visuelles avec peu de texte et une progression logique.
- Terminer par une synthèse reliant technologies web, moteur C++, sécurité noyau et infrastructure réseau.

## Points à maîtriser

- Expliquer une architecture technique avec des phrases courtes et un vocabulaire accessible.
- Présenter avantages, limites et implications éthiques d’une solution.
- Prononcer clairement les nombres, sigles et termes spécialisés.
- Préparer des réponses aux questions sur la sécurité, la vie privée et les performances.
