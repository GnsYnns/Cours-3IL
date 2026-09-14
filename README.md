<div align="center">

# 📚 Cours 3IL — Ingénierie informatique

### Supports de cours, travaux dirigés, travaux pratiques, examens et fiches de révision

![Semestres](https://img.shields.io/badge/Semestres-2-2563eb?style=for-the-badge)
![Matières](https://img.shields.io/badge/Matières-16-16a34a?style=for-the-badge)
![Documents](https://img.shields.io/badge/Documents-163-f59e0b?style=for-the-badge)
![Statut](https://img.shields.io/badge/Statut-En%20cours-8b5cf6?style=for-the-badge)

</div>

---

## 📑 Sommaire

- [À propos](#-à-propos)
- [Le dépôt en quelques chiffres](#-le-dépôt-en-quelques-chiffres)
- [Organisation](#-organisation)
- [Nomenclature](#-nomenclature)
- [Navigation par matière](#-navigation-par-matière)
  - [Semestre 1](#-semestre-1)
  - [Semestre 2](#-semestre-2)
  - [Semestre 3](#-semestre-3)
- [Contenu des récapitulatifs](#-contenu-des-récapitulatifs)
- [Guide d’utilisation](#-guide-dutilisation)
- [Ajouter de nouveaux documents](#-ajouter-de-nouveaux-documents)
- [Formats et ressources techniques](#-formats-et-ressources-techniques)
- [Méthode de révision](#-méthode-de-révision)
- [Environnement Python](#-environnement-python)
- [Droits d’utilisation](#-droits-dutilisation)

---

## 🎯 À propos

Ce dépôt privé centralise mes ressources pédagogiques du cursus d’ingénieur à **3IL**. Il a pour objectifs de conserver les supports distribués pendant la formation, de regrouper les travaux réalisés et de fournir une base claire pour les révisions.

Le contenu est organisé selon trois niveaux :

1. Le **semestre** situe la période d’enseignement.
2. La **matière** regroupe toutes les ressources d’une unité d’enseignement.
3. Le **type de document** distingue cours, exercices, pratiques et évaluations.

Chaque matière dispose également d’un fichier `Récapitulatif.md` détaillé. Celui-ci synthétise les définitions, méthodes, formules, algorithmes, outils et points importants réellement présents dans les supports.

---

## 📊 Le dépôt en quelques chiffres

| Élément                  | Quantité |
| ------------------------ | -------: |
| Semestres documentés     |        3 |
| Matières disponibles     |       17 |
| Documents normalisés     |      165 |
| Récapitulatifs détaillés |       16 |
| Documents du semestre 1  |       59 |
| Documents du semestre 2  |      104 |
| Documents du semestre 3  |        2 |

Les fichiers techniques associés aux TP — code source, archives, jeux de données, modèles entraînés ou images — sont conservés séparément dans des dossiers `Ressources/` et ne sont pas inclus dans le total des documents normalisés.

---

## 🗂️ Organisation

```text
Cours-3IL/
├── README.md
├── Semestre 1/
│   └── Matière/
│       ├── CM/
│       │   ├── CM_01.pdf
│       │   └── Ressources/
│       ├── TD/
│       │   └── TD_01.pdf
│       ├── TP/
│       │   ├── TP_01.ipynb
│       │   └── Ressources/
│       ├── Exam/
│       │   └── Exam_01.pdf
│       └── Récapitulatif.md
└── Semestre 2/
    └── Matière/
        ├── CM/
        ├── TD/
        ├── TP/
        ├── Exam/
        └── Récapitulatif.md
```

Seuls les dossiers correspondant à des ressources existantes sont créés.

| Dossier            | Contenu                                                              |
| ------------------ | -------------------------------------------------------------------- |
| `CM/`              | Cours magistraux, supports théoriques, diaporamas et fiches de cours |
| `TD/`              | Exercices, études dirigées, énoncés et corrections                   |
| `TP/`              | Manipulations, notebooks, projets et mises en pratique               |
| `Exam/`            | Examens, partiels, contrôles, QCM, annales et corrections            |
| `Ressources/`      | Code, données, modèles, images ou archives nécessaires à un document |
| `Récapitulatif.md` | Synthèse structurée des notions de la matière                        |

---

## 🏷️ Nomenclature

Tous les documents pédagogiques suivent le format :

```text
Type_Numero.format
```

| Élément  | Signification                                      | Exemple |
| -------- | -------------------------------------------------- | ------- |
| `Type`   | Catégorie du document : `CM`, `TD`, `TP` ou `Exam` | `TP`    |
| `Numero` | Position logique sur deux chiffres                 | `03`    |
| `format` | Extension d’origine du document                    | `ipynb` |

Exemples complets :

- `CM_01.pdf` : premier support de cours magistral.
- `TD_02.docx` : deuxième travail dirigé.
- `TP_03.ipynb` : troisième notebook de travaux pratiques.
- `Exam_01.pdf` : première ressource d’évaluation.

Plusieurs fichiers représentant le même support peuvent partager un numéro lorsqu’ils utilisent des formats différents, par exemple `CM_01.pdf` et `CM_01.tex`.

---

## 🚀 Navigation par matière

### 🍂 Semestre 1

#### Informatique et conception

| Matière                                  |                                   Récapitulatif                                    |                                  CM                                  |               TD               | TP  | Exam |
| ---------------------------------------- | :--------------------------------------------------------------------------------: | :------------------------------------------------------------------: | :----------------------------: | :-: | :--: |
| **Base de données**                      |             [📝](./Semestre%201/Base%20de%20données/Récapitulatif.md)              |             [1](./Semestre%201/Base%20de%20données/CM/)              |               —                |  —  |  —   |
| **C-Unix**                               |                    [📝](./Semestre%201/C-Unix/Récapitulatif.md)                    |                    [1](./Semestre%201/C-Unix/CM/)                    | [3](./Semestre%201/C-Unix/TD/) |  —  |  —   |
| **Conception de Systèmes d’Information** | [📝](./Semestre%201/Conception%20de%20Systèmes%20d%27Information/Récapitulatif.md) | [2](./Semestre%201/Conception%20de%20Systèmes%20d%27Information/CM/) |               —                |  —  |  —   |

#### Mathématiques et statistiques

| Matière                          |                             Récapitulatif                              |                            CM                             | TD  |                          TP                          |                            Exam                            |
| -------------------------------- | :--------------------------------------------------------------------: | :-------------------------------------------------------: | :-: | :--------------------------------------------------: | :--------------------------------------------------------: |
| **Compléments mathématiques**    |   [📝](./Semestre%201/Compléments%20mathématiques/Récapitulatif.md)    |   [11](./Semestre%201/Compléments%20mathématiques/CM/)    |  —  | [13](./Semestre%201/Compléments%20mathématiques/TP/) |   [8](./Semestre%201/Compléments%20mathématiques/Exam/)    |
| **Probabilités et statistiques** | [📝](./Semestre%201/Probabilités%20et%20statistiques/Récapitulatif.md) | [14](./Semestre%201/Probabilités%20et%20statistiques/CM/) |  —  |                          —                           | [2](./Semestre%201/Probabilités%20et%20statistiques/Exam/) |

#### Sciences humaines

| Matière           |                    Récapitulatif                    |                  CM                   | TD  | TP  | Exam |
| ----------------- | :-------------------------------------------------: | :-----------------------------------: | :-: | :-: | :--: |
| **Communication** | [📝](./Semestre%201/Communication/Récapitulatif.md) | [4](./Semestre%201/Communication/CM/) |  —  |  —  |  —   |

### 🌱 Semestre 2

#### Développement et architecture

| Matière                              |                                Récapitulatif                                 |                               CM                               |                           TD                           |                               TP                               |                               Exam                               |
| ------------------------------------ | :--------------------------------------------------------------------------: | :------------------------------------------------------------: | :----------------------------------------------------: | :------------------------------------------------------------: | :--------------------------------------------------------------: |
| **Architectures micro-services**     |     [📝](./Semestre%202/Architectures%20micro-services/Récapitulatif.md)     |                               —                                | [3](./Semestre%202/Architectures%20micro-services/TD/) |     [3](./Semestre%202/Architectures%20micro-services/TP/)     |                                —                                 |
| **Concepts orientés objets avancés** | [📝](./Semestre%202/Concepts%20orientés%20objets%20avancés/Récapitulatif.md) | [1](./Semestre%202/Concepts%20orientés%20objets%20avancés/CM/) |                           —                            | [1](./Semestre%202/Concepts%20orientés%20objets%20avancés/TP/) | [2](./Semestre%202/Concepts%20orientés%20objets%20avancés/Exam/) |

#### Mathématiques, données et intelligence artificielle

| Matière                             |                               Récapitulatif                               |                       CM                        |                             TD                              |                             TP                              |                             Exam                              |
| ----------------------------------- | :-----------------------------------------------------------------------: | :---------------------------------------------: | :---------------------------------------------------------: | :---------------------------------------------------------: | :-----------------------------------------------------------: |
| **Méthodes linéaires multivariées** | [📝](./Semestre%202/Méthodes%20linéaires%20multivariées/Récapitulatif.md) |                        —                        | [1](./Semestre%202/Méthodes%20linéaires%20multivariées/TD/) | [7](./Semestre%202/Méthodes%20linéaires%20multivariées/TP/) | [2](./Semestre%202/Méthodes%20linéaires%20multivariées/Exam/) |
| **Optimisation**                    |            [📝](./Semestre%202/Optimisation/Récapitulatif.md)             |      [5](./Semestre%202/Optimisation/CM/)       |            [1](./Semestre%202/Optimisation/TD/)             |            [3](./Semestre%202/Optimisation/TP/)             |                               —                               |
| **Réseaux de neurones**             |       [📝](./Semestre%202/Réseaux%20de%20neurones/Récapitulatif.md)       | [4](./Semestre%202/Réseaux%20de%20neurones/CM/) |                              —                              |       [6](./Semestre%202/Réseaux%20de%20neurones/TP/)       |       [1](./Semestre%202/Réseaux%20de%20neurones/Exam/)       |
| **Théorie des graphes**             |       [📝](./Semestre%202/Théorie%20des%20graphes/Récapitulatif.md)       | [4](./Semestre%202/Théorie%20des%20graphes/CM/) |       [4](./Semestre%202/Théorie%20des%20graphes/TD/)       |       [3](./Semestre%202/Théorie%20des%20graphes/TP/)       |       [2](./Semestre%202/Théorie%20des%20graphes/Exam/)       |

#### Réseaux

| Matière            |                     Récapitulatif                      |                    CM                    | TD  |                    TP                    | Exam |
| ------------------ | :----------------------------------------------------: | :--------------------------------------: | :-: | :--------------------------------------: | :--: |
| **Réseaux TCP-IP** | [📝](./Semestre%202/Réseaux%20TCP-IP/Récapitulatif.md) | [3](./Semestre%202/Réseaux%20TCP-IP/CM/) |  —  | [6](./Semestre%202/Réseaux%20TCP-IP/TP/) |  —   |

#### Économie, anglais et expérience professionnelle

| Matière                   |                          Récapitulatif                          |                        CM                         |                        TD                         |                         TP                         |                        Exam                         |
| ------------------------- | :-------------------------------------------------------------: | :-----------------------------------------------: | :-----------------------------------------------: | :------------------------------------------------: | :-------------------------------------------------: |
| **Anglais (S6)**          |    [📝](./Semestre%202/Anglais%20%28S6%29/Récapitulatif.md)     |                         —                         |                         —                         |     [2](./Semestre%202/Anglais%20%28S6%29/TP/)     |                          —                          |
| **Économie d’entreprise** | [📝](./Semestre%202/Economie%20d%27entreprise/Récapitulatif.md) | [9](./Semestre%202/Economie%20d%27entreprise/CM/) | [6](./Semestre%202/Economie%20d%27entreprise/TD/) | [16](./Semestre%202/Economie%20d%27entreprise/TP/) | [4](./Semestre%202/Economie%20d%27entreprise/Exam/) |
| **Missions d’entreprise** | [📝](./Semestre%202/Missions%20d%27entreprise/Récapitulatif.md) |                         —                         |                         —                         | [5](./Semestre%202/Missions%20d%27entreprise/TP/)  |                          —                          |

### 🌿 Semestre 3

#### Développement et programmation

| Matière                       |                             Récapitulatif                             |                                       CM                                       | TD  |                                       TP                                       | Exam |
| ----------------------------- | :-------------------------------------------------------------------: | :----------------------------------------------------------------------------: | :-: | :----------------------------------------------------------------------------: | :--: |
| **Programmation professionnelle** |                                   —                                   | [1](./Semestre%203/Programmation%20professionnelle/CM/) |  —  | [1](./Semestre%203/Programmation%20professionnelle/TP/) |  —   |

Le nombre affiché dans chaque colonne correspond au nombre de documents directement disponibles dans la catégorie.

---

## 🧠 Contenu des récapitulatifs

Les fichiers `Récapitulatif.md` ne sont pas de simples listes de chapitres. Ils sont conçus comme des fiches de révision et contiennent selon la matière :

- Les définitions et le vocabulaire essentiels.
- Les formules et relations à connaître.
- Les méthodes de résolution étape par étape.
- Les algorithmes et leurs conditions d’application.
- Les outils, bibliothèques ou commandes utilisés en TP.
- Les erreurs fréquentes et contrôles de cohérence.
- Une section **Points à maîtriser** avant une évaluation.

Il est conseillé de commencer chaque révision par cette fiche, puis d’ouvrir le support correspondant lorsqu’un point nécessite davantage de détails.

---

## 📖 Guide d’utilisation

### Consulter une matière

1. Choisir le semestre dans la navigation ci-dessus.
2. Ouvrir le `Récapitulatif.md` pour obtenir une vue d’ensemble.
3. Lire les `CM` dans l’ordre numérique.
4. Vérifier sa compréhension avec les `TD`.
5. Mettre les notions en pratique avec les `TP`.
6. Terminer par les ressources du dossier `Exam` en temps limité.

### Utiliser un notebook Jupyter

```bash
jupyter notebook
```

Ouvrir ensuite le fichier `TP_XX.ipynb` souhaité. Les données ou modèles nécessaires se trouvent, lorsqu’ils existent, dans le sous-dossier `Ressources/` de la même catégorie.

### Compiler une source LaTeX

```bash
pdflatex CM_01.tex
```

Les fichiers temporaires de compilation comme `.aux`, `.log` ou `.out` sont ignorés par Git.

### Lire un document bureautique

Les fichiers PDF sont directement consultables. Les formats DOCX, PPTX, ODT, XLSX et ODS nécessitent une suite bureautique compatible telle que LibreOffice ou Microsoft Office.

---

## ➕ Ajouter de nouveaux documents

Pour conserver une arborescence homogène :

1. Identifier la matière et la catégorie du nouveau document.
2. Créer le dossier `CM`, `TD`, `TP` ou `Exam` uniquement s’il n’existe pas encore.
3. Repérer le dernier numéro utilisé dans cette catégorie.
4. Renommer le fichier avec le numéro suivant sur deux chiffres.
5. Placer les dépendances techniques dans un sous-dossier `Ressources/`.
6. Mettre à jour le `Récapitulatif.md` avec les nouvelles notions.
7. Actualiser les compteurs du tableau de navigation et les statistiques globales.

Exemple : après `TP_03.ipynb`, le notebook suivant devient `TP_04.ipynb`.

### Règles de classement

- Un document explicitement nommé examen, partiel, contrôle, DS, QCM ou annale est placé dans `Exam/` en priorité.
- Un support théorique ou un diaporama de cours va dans `CM/`.
- Une feuille d’exercices ou un énoncé dirigé va dans `TD/`.
- Un notebook, une manipulation, un projet ou un fichier nécessitant des données va dans `TP/`.
- Une correction reste dans la même catégorie que son énoncé.

---

## 🧰 Formats et ressources techniques

Le dépôt contient plusieurs types de fichiers :

| Format          | Usage principal                                   |
| --------------- | ------------------------------------------------- |
| `.pdf`          | Supports finalisés, exercices et examens          |
| `.docx`, `.odt` | Documents bureautiques modifiables                |
| `.pptx`         | Diaporamas de cours ou de présentation            |
| `.ipynb`        | Travaux pratiques Python et analyses interactives |
| `.xlsx`, `.ods` | Exercices de comptabilité et feuilles de calcul   |
| `.tex`          | Sources LaTeX de documents compilés               |
| `.py`, `.java`  | Scripts, exercices et projets de programmation    |
| `.zip`, `.7z`   | Ressources distribuées avec certains TP           |
| `.keras`        | Modèles de réseaux de neurones entraînés          |

Les noms des ressources techniques internes ne sont pas normalisés lorsqu’ils sont référencés directement par du code. Les renommer pourrait casser les chemins utilisés dans les notebooks, scripts ou projets.

---

## ✅ Méthode de révision

Une progression recommandée pour chaque matière :

1. **Repérage** — Lire le récapitulatif complet et identifier les notions inconnues.
2. **Compréhension** — Revenir aux CM concernés et reformuler les définitions avec ses propres mots.
3. **Application** — Refaire les TD sans consulter immédiatement les solutions.
4. **Pratique** — Exécuter les TP, modifier les paramètres et expliquer les résultats obtenus.
5. **Mémorisation** — Construire une fiche courte avec formules, commandes et pièges principaux.
6. **Évaluation** — Traiter un examen ou une annale dans les conditions réelles.
7. **Correction** — Noter les erreurs récurrentes et mettre à jour la fiche de révision.

---

## 🐍 Environnement Python

Les TP utilisent Python (notebooks Jupyter, scripts `.py`). Pour uniformiser les installations entre les différentes machines, un environnement virtuel `.venv` est créé à la racine du dépôt.

### Prérequis

- Python 3.9 à 3.12 installé (le plus stable avec TensorFlow/Keras).
- Sous Python 3.13 ou 3.14, TensorFlow et Keras ne sont pas disponibles ; le script installe les autres bibliothèques quand même.

### Installation / mise à jour

```bash
python3 setup_python.py
```

ou, pour forcer un interpréteur compatible :

```bash
python3.12 setup_python.py
```

Le script va :

1. Créer ou mettre à jour le venv `.venv`.
2. Mettre à jour `pip`.
3. Installer/mettre à jour les paquets depuis `requirements.txt`.
4. Enregistrer le venv comme noyau Jupyter pour VS Code.

### Utilisation dans VS Code

Après installation :

```text
Ctrl+Shift+P → Python: Select Interpreter → .venv
```

Pour ouvrir Jupyter dans le venv :

```bash
.venv/bin/jupyter lab
```

### Paquets installés

Les principales bibliothèques : `numpy`, `pandas`, `scipy`, `matplotlib`, `scikit-learn`, `networkx`, `statsmodels`, `jupyterlab`, `ipykernel`, `openpyxl`, `Pillow`.
`tensorflow` et `keras` sont installés uniquement si le venv utilise Python ≤ 3.12.

### Nettoyage

Le dossier `.venv` est ignoré par Git (voir `.gitignore`). Il est recréé sur chaque machine avec `setup_python.py`.

---

## ⚖️ Droits d’utilisation

Ce dépôt contient des ressources pédagogiques issues du cursus **3IL Ingénieurs** ainsi que des travaux et synthèses personnels.

- Les supports officiels restent la propriété intellectuelle de leurs auteurs et de l’établissement.
- Les notes, récapitulatifs et travaux personnels sont destinés à un usage éducatif.
- Les documents ne doivent pas être redistribués commercialement.
- Toute diffusion publique doit respecter les droits des auteurs et les éventuelles informations confidentielles.

---

<div align="center">

**Dépôt de travail personnel — cursus d’ingénieur informatique à 3IL**

_Organisation par semestre, matière et type de ressource._

</div>
