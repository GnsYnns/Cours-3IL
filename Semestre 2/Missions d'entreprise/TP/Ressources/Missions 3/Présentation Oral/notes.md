# Notes de présentation — Mission 3
**Durée cible : 10 minutes**

---

## Diapo 1 — Titre `[0:30]`

Bonjour à tous. Je m'appelle Yannis Gonos, apprenti ingénieur à 3iL en alternance chez Iveco France sur le site de Haute-Goulaine. Pour cette troisième mission, je vais vous présenter l'étude que j'ai menée sur le système d'information du site : son infrastructure, son environnement logiciel et la modélisation de ses flux.

---

## Diapo 2 — Sommaire `[0:30]`

La présentation s'articule en quatre parties : le contexte, l'étude du flux BPMN, l'architecture matérielle et logicielle, puis mon analyse critique en tant qu'ingénieur.

---

## Diapo 3 — Contexte `[1:00]`

Iveco France est un constructeur de véhicules industriels. Le siège est à Guyancourt, mais je travaille sur un site atypique : Haute-Goulaine. Ce n'est pas une antenne commerciale — c'est un vrai centre de développement logiciel autonome dont la mission est de créer et maintenir les outils métiers utilisés par tout le réseau de concessions. L'équipe est petite : cinq personnes, dont moi en tant qu'apprenti développeur PHP sur le Dashboard principal.

La mission 3 m'a demandé d'étudier le SI selon trois axes : les flux, l'architecture matérielle, et l'environnement logiciel.

---

## Diapo 4 — Flux BPMN : Problématique `[1:00]`

Le premier axe porte sur le flux de gestion des incidents. Avant la solution actuelle, le support reposait sur des e-mails et des appels téléphoniques : aucune traçabilité, aucun contexte technique capturé. Le développeur recevait un ticket vague sans savoir quelle page, quel utilisateur, quelle erreur. J'ai modélisé ce flux en BPMN 2.0 — une notation normalisée qui représente les interactions entre acteurs via des couloirs. Le flux s'organise en 4 lanes : l'utilisateur en concession, la plateforme technique, le management, et le développeur.

---

## Diapo 5 — Diagramme BPMN `[1:30]`

Voici le diagramme. L'utilisateur en concession clique sur "Besoin d'assistance" dans le Dashboard. Instantanément, un script backend capture les logs d'erreur, la version du navigateur, l'état de session, et envoie tout ça en JSON via l'API REST de GLPI. Le ticket est créé automatiquement, structuré et normalisé. Le management le qualifie : si c'est un vrai bug, une carte Trello est créée manuellement — c'est volontaire, c'est un filtre pour éviter de polluer le backlog des devs avec des faux positifs. Une fois le correctif poussé sur GitLab, la pipeline CI/CD se déclenche, et via un Webhook, la carte Trello est déplacée automatiquement. Le ticket GLPI est clôturé, le concessionnaire est notifié.

---

## Diapo 6 — Architecture technique `[1:30]`

Passons à l'architecture. Le site a fait le choix d'un hébergement On-Premise : tout tourne sur un seul serveur physique Linux dans nos locaux. Je vous montre les quatre blocs. D'abord, le réseau extérieur : les concessionnaires accèdent uniquement via un VPN chiffré, derrière un pare-feu physique Orange. Ensuite le serveur hôte Linux sur lequel tourne Docker. Chaque application — Dashboard, GLPI, GitLab — est un conteneur isolé. Traefik joue le rôle de reverse proxy : il reçoit toutes les requêtes et les route vers le bon conteneur, avec gestion automatique des certificats TLS. Enfin, l'authentification est centralisée via Azure Active Directory avec SSO — un seul compte pour tous les services internes.

---

## Diapo 7 — Dette technique `[1:00]`

L'un des défis majeurs, c'est la cohabitation entre deux mondes très différents. D'un côté une stack moderne : Docker, PHP, MySQL, API REST. De l'autre, un ERP historique — Irium — dont la base de données tourne sous IBM Informix, un SGBD propriétaire. Le Dashboard doit consolider des données des deux. On utilise PHP PDO avec deux drivers distincts. La difficulté concrète : les deux bases ne parlent pas le même langage — types de dates différents, encodages incompatibles. Il faut une couche de mapping à chaque requête. C'est ce qu'on appelle la dette technique : un coût qu'on paie à chaque évolution du système.

---

## Diapo 8 — SPOF & PRA `[1:30]`

Passons à mon analyse critique. Le On-Premise offre une autonomie totale, mais il introduit un risque majeur : le SPOF, le point de défaillance unique. Tout repose sur un seul serveur physique. Un incendie, une coupure électrique, une panne hardware — et l'ensemble des concessions se retrouve sans accès au Dashboard. C'est une réalité qu'on ne peut pas ignorer.

Pour y répondre, l'entreprise a mis en place un PRA. Chaque nuit, des scripts automatisés exportent les snapshots Docker et les dumps SQL. Ces sauvegardes chiffrées sont transmises via VPN vers le siège. Le code source est sauvegardé à chaque commit sur GitLab. La limite, c'est le RTO : en cas de sinistre, il faudrait racheter un serveur, tout réinstaller — plusieurs jours d'interruption. C'est un risque évalué et accepté par le management, car un PCA en temps réel coûterait bien trop cher pour notre structure.

---

## Diapo 9 — Conclusion `[1:00]`

Pour conclure, cette mission m'a permis de passer d'une vision de développeur à une vision d'ingénieur système. Modéliser le flux BPMN m'a appris la valeur de la formalisation des responsabilités. L'étude de l'architecture m'a confronté à des compromis réels : coût, résilience, autonomie. Et l'analyse du SPOF m'a montré qu'un bon système ne suffit pas — il faut aussi penser à ce qui se passe quand il tombe.

Pour la suite, l'évolution naturelle serait une architecture hybride : garder la maîtrise locale des données sensibles, mais externaliser la redondance critique pour éliminer le SPOF.

Je vous remercie pour votre attention, je suis disponible pour vos questions.
