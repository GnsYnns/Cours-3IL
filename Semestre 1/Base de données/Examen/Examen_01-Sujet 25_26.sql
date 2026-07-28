--1. Créer une base de données dans SQL Server nommée Train et l'utiliser comme contexte d'exécution pour la suite.

--2. Créer une table Lieux avec obligatoirement un identifiant incrémenté automatiquement (id_lieu) et un nom (30 caractères maximum).

--3. Créer une table Trajets avec un identifiant incrémenté automatiquement (id_trajet), une origine (l'un des lieux), un horaire de départ (pas besoin d'être précis à 100 nanosecondes près...), une destination (un autre lieu), un horaire d'arrivée et les jours de la semaine où il circule. Mettre en place les vérifications nécessaires pour éviter des incohérences.

--4. Insérer dans votre base de données les trains circulants :
/*	Ligne Nantes -> Angers :
Lundi à Vendredi	départ à 07h05 arrivée à 07h50
Tous les jours		départ à 07h44 arrivée à 08h28
Le samedi			départ à 09h40 arrivée à 10h23
	Ligne Angers -> Nantes :
Lundi à Vendredi	départ à 08h00 arrivée à 08h47
Tous les jours		départ à 08h48 arrivée à 09h33
	Ligne Nantes -> Cholet :
Tous les jours		départ à 10h33 arrivée à 11h02
	Ligne Cholet -> Nantes :
Tous les jours		départ à 07h55 arrivée à 08h32
*/

--5. À la suite de nouveaux horaires, tous les trains circulant au moins les jours de semaine partent et arrivent 10 minutes plus tôt

--6. Afficher la liste des noms des lieux présents dans votre base de données

--7. Afficher le nombre de trains circulant sur chaque trajet dans chaque sens
/*
Exemple :
départ                         destination                    nb_trajets
------------------------------ ------------------------------ -----------
Angers                         Nantes                         2
Cholet                         Nantes                         1
Nantes                         Angers                         3
Nantes                         Cholet                         1
*/

--8. Afficher les trajets entre Nantes et Angers triés par temps de trajet croissant
/*
Exemple :
horaire_depart   horaire_dest     duree
---------------- ---------------- -----------
09:40:00         10:23:00         43
07:34:00         08:18:00         44
06:55:00         07:40:00         45
*/

--9. Créer une vue permettant de visualiser les trains circulant durant les jours de semaine avec les colonnes suivantes : id_trajet, id_lieu_depart, horaire_depart, id_lieu_dest et horaire_dest

--10. Afficher la fiche horaire Nantes -> Angers (uniquement ce sens) suivant le format suivant :
/*
De Nantes vers Angers
 - départ à 6h55 arrivée à 7h40
 - départ à 7h34 arrivée à 8h18
 - départ à 9h40 arrivée à 10h23
*/

--11. Les trains de votre base de données circulent sur des lignes où les dépassements ne sont pas possibles. Mettre en place les vérifications nécessaires pour interdire cela.

--12. Certains trains peuvent être des omnibus desservant les gares intermédiaires du parcours. Par exemple, un train Nantes-Angers peut desservir les gares d'Ancenis et de Varades avec des arrêts d'une durée d'une minute.
-- Quelles modifications apporter afin de pouvoir stocker ce type d'information ?
