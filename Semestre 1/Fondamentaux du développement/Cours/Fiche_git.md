Bonjour. En tant qu'expert en techniques d'apprentissage, j'ai structuré ces fiches pour maximiser la rétention mémorielle (chunking) et l'application pratique.

Pour un niveau ingénieur, il ne s'agit pas seulement de connaître la commande, mais de comprendre le **flux de données** (Data Flow) et la **manipulation de l'historique**.

J'ai regroupé les 21 commandes et les concepts de l'activité en **5 Fiches Thématiques Logiques**.

---

### Fiche 1 : Initialisation et Configuration

_Le socle de l'environnement de travail._

#### 🎯 Définition Concise

L'étape "Bootstrap". Elle consiste à établir l'identité de l'ingénieur, sécuriser la connexion (SSH) et instancier le dépôt (localement ou par clonage).

#### 🔑 Points Clés à Retenir

- **Global vs Local :** La config peut être pour l'utilisateur (`--global`) ou par projet.
- **Authentification :** SSH est privilégié au HTTPS pour les ingénieurs (plus sûr, pas de mot de passe à chaque push).
- **Connexion :** `remote` fait le lien entre votre dossier et GitLab.

#### 💻 Commandes & Application (Détail)

| Commande         | Explication Technique                                                                           | Exemple Concret (Basé sur l'activité)                                                                                 |
| :--------------- | :---------------------------------------------------------------------------------------------- | :-------------------------------------------------------------------------------------------------------------------- |
| **`git config`** | Définit les paramètres (nom, email, alias, comportement).                                       | `git config --global user.name "Eleve 3iL"`<br>`git config --global pull.rebase false` (Politique de fusion imposée). |
| **`git init`**   | Transforme le dossier actuel en dépôt Git (crée le dossier caché `.git`).                       | `mkdir projet-pendu && cd projet-pendu`<br>`git init`                                                                 |
| **`git clone`**  | Copie intégrale d'un dépôt distant (historique + fichiers). Configure automatiquement `origin`. | `git clone git@gitlab.com:fondas-developpeur/lance-de-des.git`                                                        |
| **`git remote`** | Gère les liens vers les dépôts distants (alias d'URL).                                          | `git remote add origin git@gitlab.com:mon-user/calculatrice.git`<br>`git remote -v` (Vérifier les URLs).              |

#### 🔗 Connexions

- Lien avec **SSH** : Nécessite une paire de clés générée par `ssh-keygen` (cf. activité).
- Prérequis pour **Git Fetch/Pull/Push**.

#### 🧠 Mnémotechnique

**"C.I.C.R"** : **C**onfigurer, **I**nitialiser, **C**loner, **R**emote.

---

### Fiche 2 : Le Workflow Local (Le "Sprint")

_Le cycle de vie quotidien du code avant partage._

#### 🎯 Définition Concise

Le processus itératif de modification, de préparation (staging) et de validation (commit) du code. C'est le cœur du développement en "Sprint" de 10 minutes.

#### 🔑 Points Clés à Retenir

- **Les 3 zones :** Working Directory (Travail) -\> Staging Area (Index) -\> Repository (Commit).
- **Atomicité :** Un commit doit représenter une unité logique de travail (une fonctionnalité, un fix).
- **Propreté :** On ne commit pas de fichiers inutiles (d'où `clean`).

#### 💻 Commandes & Application (Détail)

| Commande                 | Explication Technique                                                                                   | Exemple Concret (Basé sur l'activité)                                                                                     |
| :----------------------- | :------------------------------------------------------------------------------------------------------ | :------------------------------------------------------------------------------------------------------------------------ |
| **`git status`**         | **L'outil de diagnostic.** Affiche l'état des fichiers (modifiés, stagés, untracked).                   | `git status` (À lancer avant chaque add ou commit pour vérifier ce qu'on fait).                                           |
| **`git add`**            | Déplace les modifs du répertoire de travail vers l'index (Staging). Prépare la "photo".                 | `git add Main.java` (Ajoute le fichier)<br>`git add .` (Ajoute tout le dossier).                                          |
| **`git commit`**         | Enregistre l'index dans l'historique avec un message. Crée un point de sauvegarde SHA-1.                | `git commit -m "Feat: Ajout du lancer de dés"`                                                                            |
| **`git commit --amend`** | Modifie le _dernier_ commit (message ou contenu oublié). Change le SHA-1 (Attention si déjà poussé \!). | `git add oubli.py`<br>`git commit --amend -m "Feat: Lancer dés + oubli"`                                                  |
| **`git clean`**          | Supprime les fichiers _non trackés_ (bruit) du répertoire de travail.                                   | `git clean -fd` (Force la suppression des fichiers et dossiers non suivis, ex: fichiers temporaires de compilation Java). |

#### 🔗 Connexions

- Lien avec **Git Reset** : Pour annuler un `add`.
- Lien avec **Markdown** : Le README.md est souvent le premier fichier passant par ce cycle.

#### 🧠 Mnémotechnique

**"SAC"** : **S**tatus (Vérifier), **A**dd (Préparer), **C**ommit (Valider).

---

### Fiche 3 : Navigation et Branches

_Travailler en parallèle sans casser le code principal._

#### 🎯 Définition Concise

La gestion des contextes de développement isolés. Permet de développer la "Calculatrice" sans gêner le "Jeu de dés", ou une feature Java sans casser le Python.

#### 🔑 Points Clés à Retenir

- **HEAD :** Le pointeur qui dit "Vous êtes ici".
- **Isolation :** Une branche est juste un pointeur mobile vers un commit.
- **Sécurité :** `reflog` est votre filet de sécurité si vous perdez un commit.

[Image of git branching model visualization]

#### 💻 Commandes & Application (Détail)

| Commande           | Explication Technique                                                                              | Exemple Concret (Basé sur l'activité)                                                                          |
| :----------------- | :------------------------------------------------------------------------------------------------- | :------------------------------------------------------------------------------------------------------------- |
| **`git branch`**   | Liste, crée ou supprime des branches.                                                              | `git branch` (Lister)<br>`git branch feature-python` (Créer la branche pour le dev Python).                    |
| **`git checkout`** | **Le couteau suisse.** Change de branche (déplace HEAD) ou restaure des fichiers.                  | `git checkout feature-python` (Basculer sur la branche)<br>`git checkout -b feature-java` (Créer et basculer). |
| **`git log`**      | Affiche l'historique des commits (auteur, date, SHA-1).                                            | `git log --oneline --graph` (Vision synthétique de l'historique du binôme).                                    |
| **`git reflog`**   | Journal de bord des mouvements de HEAD. Permet de retrouver des commits "perdus" (non référencés). | `git reflog` (Si vous avez fait un hard reset par erreur, retrouvez le SHA-1 ici).                             |

#### 🔗 Connexions

- Lien avec **Git Merge** : Les branches sont faites pour être fusionnées.
- Lien avec **Git Stash** : Si on veut changer de branche sans commit (non listé mais essentiel ingénieur).

#### 🧠 Mnémotechnique

**"L'arbre généalogique"** : `Branch` crée une nouvelle lignée, `Checkout` saute d'une branche à l'autre, `Log` lit l'histoire de la famille.

---

### Fiche 4 : Synchronisation (Collaborer en Binôme)

_L'échange de données avec le serveur (GitLab)._

#### 🎯 Définition Concise

L'alignement de votre historique local avec celui du dépôt distant. C'est crucial pour l'activité en binôme ("Sprint de 5 minutes").

#### 🔑 Points Clés à Retenir

- **Fetch vs Pull :** `Fetch` regarde ce qui a changé. `Pull` regarde ET applique les changements.
- **Conflits :** Inévitables quand on travaille à deux sur le même fichier.
- **Upstream :** Le lien entre votre branche locale et la branche distante.

#### 💻 Commandes & Application (Détail)

| Commande        | Explication Technique                                                                              | Exemple Concret (Basé sur l'activité)                                                     |
| :-------------- | :------------------------------------------------------------------------------------------------- | :---------------------------------------------------------------------------------------- |
| **`git fetch`** | Télécharge les objets et références depuis le dépôt distant sans modifier vos fichiers de travail. | `git fetch origin` (Je veux voir ce que mon binôme a fait sans l'intégrer tout de suite). |
| **`git pull`**  | Combinaison de `git fetch` + `git merge`. Met à jour votre branche courante.                       | `git pull origin main` (Récupérer le travail du binôme avant de commencer mon sprint).    |
| **`git push`**  | Envoie vos commits locaux vers le dépôt distant.                                                   | `git push origin feature-java` (Envoyer mon code pour la Pull Request/Merge Request).     |

#### 🔗 Connexions

- Lien avec **SSH** : Utilisé pour le transport sécurisé lors du push/pull.
- Lien avec **Fork** : Souvent on push sur son Fork (`origin`) et on pull depuis le dépôt original (`upstream`).

#### 🧠 Mnémotechnique

**"Tirer et Pousser"** : Comme une porte. Je **Tire** (`Pull`) les infos vers moi, je **Pousse** (`Push`) mon travail vers les autres.

---

### Fiche 5 : Intégration et Réécriture (Niveau Avancé)

_Assembler le puzzle et corriger les erreurs._

#### 🎯 Définition Concise

Méthodes pour combiner des historiques divergents (Binôme A et Binôme B) ou pour revenir en arrière de manière propre ou destructive.

#### 🔑 Points Clés à Retenir

- **Merge vs Rebase :** Merge crée un commit de fusion (trace historique). Rebase réécrit l'histoire pour qu'elle soit linéaire (plus propre, mais dangereux sur branches partagées).
- **Destructif vs Non-destructif :** `Reset` peut perdre des données. `Revert` crée un nouveau commit "contraire" (sûr).

#### 💻 Commandes & Application (Détail)

| Commande            | Explication Technique                                                                       | Exemple Concret (Basé sur l'activité)                                                                                                |
| :------------------ | :------------------------------------------------------------------------------------------ | :----------------------------------------------------------------------------------------------------------------------------------- |
| **`git merge`**     | Fusionne deux historiques. Si conflit, nécessite une résolution manuelle.                   | `git checkout main`<br>`git merge feature-python` (Intègre le dev Python dans le main).                                              |
| **`git rebase`**    | "Rejoue" vos commits au sommet d'une autre branche.                                         | `git checkout feature-java`<br>`git rebase main` (Met à jour ma branche avec le main, comme si j'avais commencé à coder maintenant). |
| **`git rebase -i`** | **Mode Interactif.** Permet de fusionner (squash), éditer ou supprimer des commits passés.  | `git rebase -i HEAD~3` (Nettoyer mes 3 derniers commits "brouillon" avant de faire la Pull Request).                                 |
| **`git reset`**     | Déplace HEAD et la branche courante vers un commit spécifique. 3 modes : Soft, Mixed, Hard. | `git reset --hard HEAD~1` (Annule tout le travail du dernier sprint - **Attention Danger**).                                         |
| **`git revert`**    | Crée un _nouveau_ commit qui est l'inverse du commit ciblé.                                 | `git revert <SHA-1>` (Annule le bug introduit par le binôme sans modifier l'historique passé).                                       |

#### 🔗 Connexions

- Lien avec **Pull Requests** : Dans l'activité, on utilise les PR pour merger, mais comprendre le merge local est vital en cas de conflit.
- Lien avec **Config** : `pull.rebase false` force le comportement de fusion classique.

#### 🧠 Mnémotechnique

- **Merge** = Tresse (deux fils en deviennent un).
- **Rebase** = Déménagement (je prends ma base et je la pose ailleurs).
- **Revert** = Ctrl+Z public (tout le monde voit l'annulation).

---

### Prochaine étape pour vous

Voulez-vous que je vous génère un **Quiz de mise en situation** ("Que faites-vous si... ?") basé spécifiquement sur les erreurs potentielles lors de l'activité de binômage décrite (ex: conflit de fusion sur le fichier README.md) ?
