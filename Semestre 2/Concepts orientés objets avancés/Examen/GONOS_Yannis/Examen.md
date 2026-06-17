# Exercice 1.1

## Diagramme de classes UML

```
classDiagram
    direction TB
    
    class Ressource {
        <<abstract>>
        -String titre
        -int anneePublication
        -String id
        +getTitre() String
        +getAnneePublication() int
        +getId() String
    }
    
    class Livre {
        // Attributs spécifiques
    }
    
    class DVD {
        // Attributs spécifiques
    }
    
    class JeuVideo {
        // Attributs spécifiques
    }
    
    class Abonne {
        // Attributs spécifiques
        -List~Emprunt~ emprunts
        +emprunter(Ressource) Emprunt
        +retourner(Emprunt) void
        +getEmpruntsEnCours() List~Emprunt~
    }
    
    class Emprunt {
        -String id
        -Date dateEmprunt
        -Date dateRetourPrevu
        -Date dateRetourEffectif
        -boolean estRetourne
        +prolonger(int jours) void
        +estEnRetard() boolean
    }
    
    Ressource <|-- Livre
    Ressource <|-- DVD
    Ressource <|-- JeuVideo
    Abonne "1" --> "*" Emprunt : effectue
    Emprunt "*" --> "1" Ressource : concerne
```

# Exercice 1.2

1. Héritage pour les types de ressources

Classe abstraite Ressource avec sous-classes Livre, DVD, JeuVideo.
Les trois types partagent les attributs communs (titre, anneePublication, id) définis dans l'énoncé. L'héritage factorise ce code commun et permet de traiter toute ressource de manière polymorphe. La classe est abstraite car on ne peut pas avoir de "ressource générique" sans type précis. Chaque sous-classe ajoute ses spécificités.

2. Classe Emprunt comme entité d'association

La classe Emprunt est une classe d'association entre Abonne et Ressource.
Un emprunt possède ses propres attributs (dateEmprunt, dateRetourPrevu) et son propre cycle de vie. Modéliser l'emprunt comme simple relation binaire perdrait l'historique et les dates. Cette classe permet de gérer les prolongations, les retards, et conserve l'historique même après retour (via dateRetourEffectif).

3. Association Abonne → Emprunt (1..*)

Un abonné peut avoir plusieurs emprunts simultanés.
L'énoncé précise explicitement "un abonné peut emprunter plusieurs ressources simultanément". La liste emprunts dans Abonne permet de naviguer facilement vers les emprunts en cours. La cardinalité 1..* côté Emprunt garantit qu'un emprunt appartient toujours à un abonné.

4. Association Emprunt → Ressource (1..1)

Un emprunt concerne une seule ressource.
Cette cardinalité reflète le cas d'usage métier standard. Si un abonné veut emprunter 3 livres, il crée 3 emprunts distincts. Cette granularité permet de gérer des retours partiels et des dates de retour différentes par ressource.

5. Encapsulation et responsabilités

Attributs privés avec getters, méthodes métier (emprunter, retourner, prolonger).
L'encapsulation respecte le principe de masquage d'information. Les méthodes métier centralisent la logique (vérification des limites d'emprunt, calcul des dates) plutôt que de l'exposer dans le code client. La méthode estEnRetard() encapsule la logique de calcul du retard.

# Exercice 2.1 

## Problèmes identifiés

### Encapsulation
- Attributs public (l. 2-3) → doivent être private
- Pas de constructeur défini

### Types et généricité
- ArrayList sans type générique (l. 3) → List<Integer>
- Boucle sur Object (l. 12) → itération type-safe

### Bugs d'implémentation
- notes jamais initialisé → NullPointerException
- Division entière (l. 16) → troncature de la moyenne
- Pas de vérification liste vide (l. 16) → division par zéro
- Pas de validation des notes

### Imports
- ArrayList non importé

# Exercice 3.1

J'utilise le Polymorphisme via une Interface. L'interface MoyenPaiement définit le contrat commun (payer). Chaque classe concrète (CarteBleue, PayPal, ChequeCadeau) implémente sa propre logique. L'ApplicationPaiement peut traiter n'importe quel moyen de paiement de manière uniforme grâce au polymorphisme. Cela a pour avantage l'extensibilité (ajouter un nouveau moyen de paiement sans modifier le code existant), la séparation des responsabilités, et le respect du principe ouvert/fermé (Open/Closed Principle).

# Exercice 5.1

## Qualités de la conception

Utilisation de l'héritage et du polymorphisme
- La classe abstraite Notification définit un contrat commun via la méthode envoyer()
- Les sous-classes spécialisent le comportement pour chaque canal (Email, SMS, Push)
- Permet d'ajouter de nouveaux canaux sans modifier le code existant (principe OCP)

Simplicité
- Structure claire et facile à comprendre
- Séparation des responsabilités par canal

## Limites de la conception

Impossibilité de combiner plusieurs canaux
- Chaque notification est liée à un seul canal. Impossible d'envoyer Email+SMS simultanément sans créer une nouvelle classe hybride pour chaque combinaison (explosion combinatoire)

Pas de gestion de l'envoi différé
- La méthode envoyer() est synchrone et immédiate. Aucun mécanisme pour planifier un envoi futur

Pas de journalisation
- Aucun moyen de tracer les envois réussis/échoués. Pour ajouter du logging, il faudrait modifier chaque sous-classe (violation OCP)

Couplage fort entre contenu et canal
- La classe Notification mélange le destinataire et le mécanisme d'envoi. Le contenu du message n'est pas modélisé séparément du canal de distribution

Manque d'extensibilité pour de nouveaux modes
- L'ajout d'un nouveau mode (ex: WhatsApp) nécessite de créer une nouvelle sous-classe et potentiellement de modifier le code client qui instancie les notifications

# Exercice 5.2

## Mécanismes POO à utiliser

### 1. Composition à la place de l'héritage pour les canaux
Principe : Séparer le message (contenu) du canal d'envoi (stratégie)

Mise en œuvre :
- Créer une interface CanalNotification avec méthode envoyer(Message message)
- Des implémentations concrètes : CanalEmail, CanalSMS, CanalPush
- La classe Notification devient une composition : elle contient un Message et une liste de CanalNotification[]
- Permet de combiner plusieurs canaux sans créer de classes supplémentaires (pattern Strategy)

### 2. Pattern Decorator pour la journalisation
Principe : Ajouter des comportements (logging, retry) dynamiquement sans modifier les classes existantes

Mise en œuvre :
- Créer un CanalNotificationDecorator qui implémente CanalNotification
- CanalLogger décorateur qui journalise avant/après l'appel au canal réel
- CanalRetry décorateur qui gère les tentatives en cas d'échec
- Les décorateurs s'enchaînent : new CanalLogger(new CanalRetry(new CanalEmail()))

### 3. Pattern Proxy ou Scheduler pour l'envoi différé
Principe : Déléguer l'exécution à un moment ultérieur

Mise en œuvre :
- NotificationScheduler qui maintient une file d'attente de notifications avec leur date d'envoi
- Méthode planifier(Notification notification, Date dateEnvoi)
- Un thread ou timer vérifie périodiquement les notifications à envoyer
- Alternative : pattern Proxy avec CanalNotificationAsync qui délègue à un ExecutorService

### 4. Pattern Factory pour l'extensibilité
Principe : Découpler la création des canaux du code client

Mise en œuvre :
- CanalFactory avec méthode creerCanal(String type) retournant CanalNotification
- Permet d'ajouter de nouveaux canaux sans modifier le code client (enregistrement dynamique des types)

### 5. Pattern Observer pour les événements d'envoi
Principe : Notifier d'autres composants des événements (envoi réussi, échec)

Mise en œuvre :
- Interface NotificationListener avec méthodes onEnvoiReussi(), onEchec()
- La Notification maintient une liste d'observateurs
- Permet de déclencher des actions (logging métier, alertes) sans couplage fort

## Synthèse de l'évolution

L'évolution passe par :
- Découpler le message du canal (composition)
- Encapsuler les variations d'envoi (Strategy)
- Ajouter des comportements transversaux dynamiquement (Decorator)
- Gérer la temporalité via un scheduler/proxy
- Favoriser l'enregistrement dynamique des canaux (Factory + éventuellement Reflection pour l'extensibilité future)

Cette approche respecte les principes SOLID : SRP (séparation Message/Canal), OCP (extension via nouveaux canaux sans modification), DIP (dépendance d'abstractions).

# Exercice 5.3

Exemple de code qui pourrait être généré par l'IA :
```java
public void notifierVirement(Compte source, Compte destinataire, double montant) {
    notificationService.envoyerSMS(destinataire.getTelephone(), 
        "Virement de " + montant + "€ reçu");
}
```

Problèmes dans le contexte réel bancaire :

1. Conformité réglementaire (RGPD) : L'IA envoie le montant exact par SMS non chiffré. En réalité, les données financières sensibles ne doivent pas transiter en clair. Le code technique est correct (compile, s'exécute) mais illégal dans le contexte bancaire européen.

2. Exigence métier ignorée : La banque a une obligation légale de fournir une preuve d'envoi. L'IA génère du code fonctionnel mais sans traçabilité, rendant la banque non conforme.

3. Risque de phishing : L'IA génère un message générique "Virement reçu". Dans le contexte bancaire réel, il faut des identifiants de transaction vérifiables pour éviter les arnaques. Le code technique est correct, le produit est dangereux.

4. Accessibilité : L'IA suppose que le client a un téléphone portable. En réalité, certains clients (personnes âgées, malvoyants) nécessitent des canaux alternatifs. Le code "techniquement correct" crée de l'exclusion.

Le code peut être parfaitement valide syntaxiquement et algorithmiquement, mais inadéquat voire nocif quand on l'insère dans un contexte avec contraintes réglementaires, éthiques, de sécurité ou d'inclusion. L'IA ne comprend pas le contexte d'usage, seulement la syntaxe.