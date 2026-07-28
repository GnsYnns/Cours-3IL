--12.1 Liste des Clients (nom, prénom, adresse, code postal, ville) ayant au moins une fiche de location en cours.
SELECT DISTINCT nom, prenom prénom, adresse, cpo codePostal, ville
FROM Clients c
INNER JOIN Fiches f ON c.noCli = f.noCli
WHERE etat like 'EC';

--12.2 Détails de la fiche de location de M. Dupond Jean de Paris (avec la désignation des Articles loués, la date de départ et de retour)
SELECT f.noFic numéroFiche, designation, CONVERT(VARCHAR,depart, 103) départ, COALESCE(CONVERT(VARCHAR,retour, 103), '-') retour
FROM Clients c
INNER JOIN Fiches f ON c.noCli = f.noCli
INNER JOIN LignesFic l ON f.noFic = l.noFic
INNER JOIN Articles a ON l.refart = a.refart
INNER JOIN Modeles m ON a.noModele = m.noModele
WHERE nom = 'Dupond' AND prenom = 'Jean' AND ville = 'Paris';

--12.3 Afficher tous les Articles (référence, désignation et libellé de la catégorie) dont le libellé de la catégorie contient ski.
SELECT refart, designation, libelle
FROM Articles a
INNER JOIN Modeles m ON a.noModele = m.noModele
INNER JOIN Categories c ON m.codeCate = c.codeCate
WHERE libelle LIKE '%ski%';

--12.4 Calcul du nombre de Clients par ville et nombre total de Clients.
SELECT ville, COUNT(*) nombreClientsDeCetteVille, SUM(COUNT(*)) OVER() nombreClientsTotal
FROM Clients
GROUP BY ville;

--12.5 Calcul du nombre d’Articles actuellement en cours de location.
SELECT COUNT(*) 'nombre d''Articles en cours de location'
FROM LignesFic
WHERE retour IS NULL;

--12.6 Nombre d’Articles loués par client.
SELECT nom, prenom, COUNT(*) AS 'nombre de location effectuées'
FROM Clients c
INNER JOIN Fiches f ON c.noCli = f.noCli
INNER JOIN LignesFic l ON f.noFic = l.noFic
GROUP BY c.noCli, nom, prenom;

--12.7 Affichage des Clients qui ont effectué (ou sont en train d’effectuer) plus de 200€ de location.
SELECT nom, prenom, SUM((DATEDIFF(DAY, depart, COALESCE(retour, GETDATE()))+1)*prixJour) total
FROM Clients c
INNER JOIN Fiches f ON c.noCli = f.noCli
INNER JOIN LignesFic l ON f.noFic = l.noFic
INNER JOIN Articles a ON l.refart = a.refart
INNER JOIN Modeles m ON a.noModele = m.noModele
INNER JOIN GrilleTarifs g ON m.codeCate = g.codeCate AND m.codeGam = g.codeGam
GROUP BY c.noCli, nom, prenom
HAVING SUM((DATEDIFF(DAY, depart, COALESCE(retour, GETDATE()))+1)*prixJour) >= 200;

--12.8 Liste de tous les Articles et le nombre de fois qu’ils ont été loués.
SELECT l.refart, designation, nbloc=COUNT(*)
FROM LignesFic l
INNER JOIN Articles a ON l.refart = a.refart
INNER JOIN Modeles m ON a.noModele = m.noModele
GROUP BY l.refart, designation
ORDER BY nbloc DESC;

--12.9 Liste des Fiches (n°, nom, prénom) de moins de 150€
SELECT f.nofic, nom, prenom, total=SUM((DATEDIFF(DAY, depart, COALESCE(retour, GETDATE()))+1)*prixJour)
FROM Clients c
INNER JOIN Fiches f ON c.noCli = f.noCli
INNER JOIN LignesFic l ON f.noFic = l.noFic
INNER JOIN Articles a ON l.refart = a.refart
INNER JOIN Modeles m ON a.noModele = m.noModele
INNER JOIN GrilleTarifs g ON m.codeCate = g.codeCate AND m.codeGam = g.codeGam
GROUP BY f.noFic, nom, prenom
HAVING SUM((DATEDIFF(DAY, depart, COALESCE(retour, GETDATE()))+1)*prixJour)< 150;

--12.10 Liste de tous les Articles et le nombre de fois qu’ils ont été loués triés du plus loué à ceux qui n’ont jamais été loués.
SELECT a.refart, designation, nbloc=COUNT(l.refart)
FROM Modeles m
INNER JOIN Articles a ON m.noModele = a.noModele
LEFT OUTER JOIN LignesFic l ON a.refart = l.refart
GROUP BY a.refart, designation
ORDER BY nbloc DESC;

--12.11 Liste des Clients qui ne possèdent aucune fiche de location.
SELECT nom, prenom, ville
FROM Clients c
LEFT OUTER JOIN Fiches f ON c.noCli = f.noCli
WHERE f.noCli IS NULL;

--12.12 Liste des Fiches (noFic, nom, refart, designation) qui possèdent des Articles en cours de location depuis au moins 5 jours.
SELECT f.noFic, nom, l.refart, designation
FROM Clients c
INNER JOIN Fiches f ON c.noCli = f.noCli
INNER JOIN LignesFic l ON f.noFic = l.noFic
INNER JOIN Articles a ON l.refart = a.refart
INNER JOIN Modeles m ON a.noModele = m.noModele
WHERE retour IS NULL and DATEDIFF(DAY, depart, GETDATE())>=5;

--12.13 Établir la liste des Clients fidèles (au moins 200€ de chiffre d’affaire au cours des 12 derniers mois) qui sont des skieurs alpin (la catégorie ski alpin représente plus de 60% du montant total de l’ensemble de leurs locations).
SELECT noCli
FROM Fiches f
INNER JOIN LignesFic l ON f.noFic = l.noFic
INNER JOIN Articles a ON l.refart = a.refart
INNER JOIN Modeles m ON a.noModele = m.noModele
INNER JOIN GrilleTarifs g ON m.codeCate = g.codeCate AND m.codeGam = g.codeGam
WHERE dateCrea > DATEADD(YEAR, -1, GETDATE())
GROUP BY noCli
HAVING SUM((DATEDIFF(DAY, depart, COALESCE(retour, GETDATE()))+1)*prixJour)>=100
INTERSECT
SELECT t.nocli
FROM (
	SELECT noCli, SUM((DATEDIFF(DAY, depart, COALESCE(retour, GETDATE()))+1)*prixJour) montantTotal
	FROM Fiches f
	INNER JOIN LignesFic l ON f.noFic = l.noFic
	INNER JOIN Articles a ON l.refart = a.refart
	INNER JOIN Modeles m ON a.noModele = m.noModele
	INNER JOIN GrilleTarifs g ON m.codeCate = g.codeCate AND m.codeGam = g.codeGam
	GROUP BY noCli
) t INNER JOIN (
	SELECT noCli, SUM((DATEDIFF(DAY, depart, COALESCE(retour, GETDATE()))+1)*prixJour) montantSkiFond
	FROM Fiches f
	INNER JOIN LignesFic l ON f.noFic = l.noFic
	INNER JOIN Articles a ON l.refart = a.refart
	INNER JOIN Modeles m ON a.noModele = m.noModele
	INNER JOIN GrilleTarifs g ON m.codeCate = g.codeCate AND m.codeGam = g.codeGam
	INNER JOIN Categories c ON g.codeCate = c.codeCate
	WHERE c.libelle LIKE '%Ski%Fond%'
	GROUP BY noCli
) s ON t.noCli = s.noCli
WHERE montantSkiFond > 0.6 * montantTotal;

--12.14 Dresser le tableau de bord
WITH Locations AS (
SELECT c.libelle categorie, MONTH(depart) mois, (DATEDIFF(DAY, depart, retour)+1)*prixJour tarif
FROM LignesFic l
INNER JOIN Articles a ON l.refart = a.refart
INNER JOIN Modeles m ON a.noModele = m.noModele
INNER JOIN GrilleTarifs g ON m.codeCate = g.codeCate AND m.codeGam = g.codeGam
INNER JOIN Categories c ON g.codeCate = c.codeCate
WHERE YEAR(depart) = YEAR(GETDATE()) AND retour IS NOT NULL)
SELECT categorie, [1] Janvier, [2] Février, [3] Mars, [4] Avril, [5] Mai, [6] Juin, [7] Juillet, [8] Août, [9] Septembre, [10] Octobre, [11] Novembre, [12] Décembre
FROM Locations PIVOT(SUM(tarif) FOR mois IN([1], [2], [3], [4], [5], [6], [7], [8], [9], [10], [11], [12])) p;

--13 La création d’une vue
GO
CREATE OR ALTER VIEW MontantsFiches AS
SELECT f.nofic, etat, SUM((DATEDIFF(DAY, depart, retour)+1)*prixJour) montant
FROM Fiches f
INNER JOIN LignesFic l ON f.nofic = l.nofic
INNER JOIN Articles a ON l.refart = a.refart
INNER JOIN Modeles m ON a.noModele = m.noModele
INNER JOIN GrilleTarifs g ON m.codeCate = g.codeCate AND m.codeGam = g.codeGam
GROUP BY f.noFic, etat;
GO

SELECT * FROM MontantsFiches;
