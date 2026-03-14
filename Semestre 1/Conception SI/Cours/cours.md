# 📘 Révision : CSI & UML

Ce guide compile la théorie de tes CM et la pratique issue de tes TD et de l'annale.

## 1. Modélisation Structurelle : Le Diagramme de Classes

C'est la fondation de ton système. Les TD 1, 3 et 4 montrent qu'il faut être très précis sur le choix des relations .

### Les Relations Décortiquées


| Type de Relation | Notation UML | Exemples concrets issus des TD & Annales | Implémentation typique (Code) |
| --- | --- | --- | --- |
| **Généralisation (Héritage)** | Flèche triangle vide | Les modems et claviers sont des périphériques d'E/S. Une transaction est un achat ou une vente. | `class Clavier extends Peripherique` |
| **Association Simple** | Trait plein (avec multiplicités) | Deux personnes mariées (1..1 à 0..1). Un abonné compose un numéro de téléphone. | Attribut de type objet/liste |
| **Agrégation** | Losange vide côté contenant | Une salle d'attente accueille des patients. Un répertoire contient des fichiers. Le contenant et le contenu ont des vies indépendantes. | Tableau ou collection d'objets |
| **Composition** | Losange plein côté composite | Une pièce contient des murs. Un contrat d'édition et ses clauses particulières. Si la pièce est détruite, les murs le sont aussi. | Instanciation directe dans le constructeur |
| **Classe-Association** | Pointillés reliés à une association | L'offre faite par un acheteur sur un article à une date/prix donnés, ou la note attribuée à un vendeur. | Classe intermédiaire portant les attributs |

---

## 2. Modélisation Dynamique : Comportements et Interactions

Les TD 2 et 4 mettent l'accent sur les diagrammes d'états, de séquences et d'activités.

### Diagramme d'États-Transitions

Il modélise le cycle de vie d'un objet unique face à des événements .

* **La syntaxe clé :** `Événement [Condition ou Garde] / Action()`
* **Exemple TD2 (La Porte de Garage) :** La porte est à l'état *Fermée*. L'événement *Bouton Ouverture* déclenche l'action *Moteur Tire* et on passe à l'état *En Ouverture*. Si l'événement *Capteur Porte Ouverte* survient, l'action est *Arrêt Moteur* et on passe à l'état *Ouverte* .


* **Exemple Annale (Enchère) :** Un article passe de *Proposé* à *En Enchère*. À la date limite, il y a une condition : `[Offre > Prix Base]` on passe à *Vendu*, `[Sinon]` on passe à *En Attente* .



### Diagramme de Séquences

Il illustre l'échange chronologique de messages entre objets (instances). Très utile pour l'exercice du téléphone ou l'automatisation de l'ARGOSI .

* **Fragments combinés essentiels :**
* 
`alt` : Pour modéliser un "Si... Sinon..." (ex: Si le poste est libre on sonne, Sinon on envoie un signal occupé) .


* `opt` : Pour une option simple.
* 
`loop` : Pour répéter une action sur une liste (ex: pour chaque cassette demandée) .





### Diagramme d'Activités (Le Virement Bancaire)

Utilisé pour modéliser des flux de processus métiers complexes .

* 
**Les Couloirs (Swimlanes) :** Séparent les actions selon qui les exécute (Utilisateur, Banque de l'émetteur, Banque du bénéficiaire) .


* 
**Noeuds de décision :** Losanges pour les conditions (ex: Si le montant dépasse 12500 euros, refuser ou changer de processus) .



---

## 3. Cohérence entre Modèles (TD 4)

C'est le point crucial pour valider ton examen : tes diagrammes doivent raconter la même histoire.

* 
**Séquence vs Classes :** Si ton diagramme de séquence montre le véhicule `v1` envoyant le message `demande(eo)` au `Tunnel`, alors la classe `Tunnel` **doit** posséder l'opération `demande(sens)`.


* 
**Séquence vs États :** Les messages reçus par un objet dans un diagramme de séquence correspondent souvent aux "Événements" qui déclenchent un changement d'état dans son diagramme d'états-transitions .



---

## 4. Diagrammes de Composants & Principe de Stabilité (Nouveauté)

Ce diagramme structure l'architecture globale .

* **Composant :** Boîte avec `<<component>>`.
* 
**Interface :** Fournie (Boule) et Requise (Cavité) .



**Le Calcul de l'Instabilité (I) :**
La règle d'or est qu'un composant ne doit dépendre que de composants plus stables que lui.


$$I = \frac{CS}{CS + CE}$$

* **CS (Couplage Sortant) :** Le nombre de flèches qui sortent du composant.
* **CE (Couplage Entrant) :** Le nombre de flèches qui pointent vers le composant.
* **Interprétation :** Un composant avec beaucoup de couplage sortant ($CS$ élevé) est très instable (proche de 1). Un composant avec beaucoup de couplage entrant ($CE$ élevé) est très responsable et donc stable (proche de 0) .