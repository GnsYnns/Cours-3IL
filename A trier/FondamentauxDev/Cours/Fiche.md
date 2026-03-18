---

# 🧩 **FICHE 1 — GIT : Fondamentaux & Commandes essentielles**

## 🎯 Définition

**Git** est un système de gestion de versions décentralisé qui enregistre l’évolution d’un projet, facilite la collaboration et sécurise l’historique du code.

---

## ⭐ Points clés à retenir (5 max)

- **Snapshots, pas diffs** : Git stocke des _instantanés_ de l’état des fichiers.
- **Local → Staging → Committed** (mnémotechnique : **LSC = “Le Stage Comptabilise”**).
- Travail collaboratif facilité via **branches** & **merges**.
- Gestion d’origine **décentralisée** (chaque clone = dépôt complet).
- Conflits = normaux → doivent être résolus manuellement quand automatique impossible.

---

## 🧠 Connexions avec le cours

- Utilisation du **workflow en binôme** (fork, branche, merge, pull).
- Politique de merge choisie dans l'activité : `git config --global pull.rebase false`.
- README → documentation (voir fiche Docstrings/Documentation).
- Respect du Clean Code important pour éviter des merges difficiles.

---

## 📌 Commandes essentielles (avec exemples)

### 🔹 **1. `git init`**

Initialise un dépôt Git.

```bash
git init
```

→ Exemple : rendre versionnable un projet local.

---

### 🔹 **2. `git clone`**

Clone un dépôt distant.

```bash
git clone git@gitlab.com:moncompte/monprojet.git
```

→ Utilisé dans l’activité pour récupérer _lance-de-des_, _calculatrice_, _pendu_.

---

### 🔹 **3. `git add`**

Ajoute au **staging**.

```bash
git add fichier.py
git add .
```

→ Prépare les fichiers pour le commit.

---

### 🔹 **4. `git status`**

Affiche l’état du projet.

```bash
git status
```

→ Permet de vérifier ce qui sera committé.

---

### 🔹 **5. `git commit`**

Valide les changements.

```bash
git commit -m "Ajout de la fonction lancer_de_de"
```

#### Variante : `git commit --amend`

Corrige le dernier commit.

```bash
git commit --amend
```

---

### 🔹 **6. `git branch`**

Gestion des branches.

```bash
git branch feature-ui
git branch
```

---

### 🔹 **7. `git checkout`**

Permet de changer de branche.

```bash
git checkout feature-ui
```

---

### 🔹 **8. `git merge`**

Fusionne une branche dans une autre.

```bash
git merge feature-ui
```

→ Utilisé dans les sprints de 10 minutes.

---

### 🔹 **9. `git pull`**

Récupère + fusionne.

```bash
git pull
```

---

### 🔹 **10. `git push`**

Envoie au dépôt distant.

```bash
git push origin main
```

---

### 🔹 **11. `git fetch`**

Récupère sans fusionner.

```bash
git fetch origin
```

---

### 🔹 **12. `git reset`** (local)

Annule des changements non poussés.

```bash
git reset --hard
```

---

### 🔹 **13. `git revert`**

Crée un commit inverse.

```bash
git revert <id_commit>
```

---

### 🔹 **14. `git clean`**

Supprime les fichiers non suivis.

```bash
git clean -f
```

---

### 🔹 **15. `git rebase`** (historique linéaire)

```bash
git rebase main
```

#### Variante interactive

```bash
git rebase -i HEAD~5
```

---

### 🔹 **16. `git reflog`**

Retrouve l’historique des pointeurs.

```bash
git reflog
```

---

### 🔹 **17. `git remote`**

Gère les dépôts distants.

```bash
git remote -v
```

---

## 📘 Exemple d’application typique (activités de TP)

1. **Fork** du dépôt `lance-de-des`
2. Ajout clé SSH → `git clone`
3. Création branche : `git checkout -b dev-joueur1`
4. Développement 10 min → `git add + commit`
5. Fusion vers main → `git merge dev-joueur1`
6. Gestion éventuelle des conflits (nano automatique)
7. `git push` vers GitLab
8. Rédaction d’un **README.md** (Markdown)

---

# 🧩 **FICHE 2 — CLEAN CODING (Python)**

_Sources : fichiers du cours – citations incluses_

## 🎯 Définition

**Clean code** = code simple, lisible, facile à comprendre, modifier et maintenir. Il minimise la duplication et exprime clairement son intention .

---

## ⭐ Points clés (≤5)

- **DRY** : ne pas répéter la connaissance (éviter duplication inutile).
- **KISS** : garder le code simple et lisible.
- **Nommage propre** : des noms explicites, cohérents, prononçables.
- **Fonctions courtes** : une fonction = une seule responsabilité.
- **Commentaires utiles** : expliquer _pourquoi_, pas _ce que fait_ le code.

---

## 🧠 Connexions avec le cours

- DRY & KISS expliqués dans le support : pages sur les bonnes pratiques de variables/fonctions .
- Utilisé dans les TP Git : écrire du code lisible facilite les merges.
- Direct lien avec documentation (fichier Docstrings) .

---

## 🎯 Rappels & mnémos

### 🔹 DRY = **D**on’t **R**epeat **Y**ourself

→ "Chaque info n’a qu’une seule source de vérité".

### 🔹 KISS = **K**eep **I**t **S**imple, **S**tupid

→ "Si tu peux le simplifier, fais-le".

---

## 🧱 Principes pratiques essentiels

### ✔ Noms explicites (variables)

→ Pas d’abréviations ambiguës
Exemple :

```python
elapsed_time_in_days = 12
```

source : bonnes pratiques de nommage

---

### ✔ Fonctions courtes & un seul but

Exemple :

```python
def fetch_personnel():...
def display_personnel(data):...
```

---

### ✔ Pas de nombres magiques

```python
MAX_RETRY = 3
```

---

### ✔ Éviter les effets de bord

→ Une fonction doit être prédictive.

---

### ✔ Pas de commentaires inutiles

→ Commenter le _pourquoi_, pas le _comment_.

---

## 📘 Exemple d’application typique

Dans le projet **calculatrice** :

- noms clairs : `compute_sum`, `divide_numbers`
- séparation des responsabilités : une fonction par opération
- docstrings + tests
- éviter `if flag:` → créer deux fonctions (`to_upper`, `to_lower`)

---

# 🧩 **FICHE 3 — Documentation & Docstrings (Python)**

_Sources : fichier docstrings Python – citations incluses_

## 🎯 Définition

Une **docstring** est une chaîne placée au début d’un module, fonction ou classe, pour décrire **ce que fait** l’élément documenté. C’est un mécanisme standardisé du langage Python .

---

## ⭐ Points clés (≤5)

- Accès via `help()` et `__doc__`.
- Format recommandé : PEP 257 & PEP 8.
- Peut inclure **paramètres**, **retours**, **exemples**, **notes**, **warnings**.
- Permet la génération automatique de documentation (ex : Sphinx).
- Peut contenir des **doctests** exécutables.

---

## 🧠 Connexions avec le cours

- Clean code → moins besoin de commentaires mais nécessité d’une doc précise (cf. Table 1 du support) .
- Dans les TP Git, le **README.md** est une autre forme de documentation.
- Les doctests servent aussi de tests rapides.

---

## ✔ Structure d’une bonne docstring (PEP 257)

```python
def add(a, b):
    """
    Add two numbers together.

    :param a: first number
    :param b: second number
    :return: sum of a and b

    :Example:
    >>> add(1, 1)
    2
    """
```

Source : section exemples & balises RST

---

## 🧪 Doctests (tests dans docstring)

```python
def add(a, b):
    """
    >>> add(2, 3)
    5
    """
if __name__ == "__main__":
    import doctest
    doctest.testmod()
```

→ Affiche une erreur si le résultat ne correspond pas.

---

## 💡 Mnémotechnique : **D.E.R.E.N.**

Les 5 éléments les plus utiles d’une docstring :

- **D**escription
- **E**xemples
- **R**etour
- **E**ntrées (paramètres)
- **N**otes (warnings, seealso)

---

## 📘 Exemple d’application typique

Pour les projets **lance-de-des**, **calculatrice**, **pendu** :

- Ajouter une docstring à _chaque fonction_
- Ajouter un bloc `:Example:` avec un doctest
- Documenter le module en tête de fichier
- Compléter un README clair en Markdown

---
