USE Location;

-- 14. Afficher l'adresse du client n°1
/* Résultat attendu :
Anatole ALBERT
Rue des acacias
61000 Amiens
*/
DECLARE @identite VARCHAR(61);
DECLARE @adresse VARCHAR(120);
DECLARE @cpoVille VARCHAR(86);
SELECT @identite=CONCAT(prenom, ' ', nom), @adresse=adresse, @cpoVille=CONCAT(cpo, ' ', ville) FROM Clients WHERE noCli=1;
PRINT @identite;
PRINT @adresse;
PRINT @cpoVille;

-- 15. Écrire une requête donnant le numéro, le nom et le prénom du client
--    ainsi que le nombre de fiches à régler ou à jour de ses règlements s'il n'a aucune fiche à l'état RE
/* Résultat attendu :
noCli                                   nom                            prenom                         paiement
--------------------------------------- ------------------------------ ------------------------------ ----------------------------
1                                       ALBERT                         Anatole                        1 fiche à régler
2                                       BERNARD                        Barnabé                        à jour de ses règlements
3                                       DUPOND                         Camille                        à jour de ses règlements
4                                       DESMOULINS                     Daniel                         à jour de ses règlements
5                                       ERNEST                         Etienne                        à jour de ses règlements
6                                       FERDINAND                      François                       à jour de ses règlements
14                                      BOUTAUD                        Sabine                         à jour de ses règlements
*/
WITH FichesRE AS(SELECT * FROM Fiches WHERE etat = 'RE')
SELECT c.noCli, c.nom, c.prenom,
       CASE COUNT(f.noFic)
           WHEN 0 THEN 'à jour de ses règlements'
		   WHEN 1 THEN '1 fiche à régler'
		   ELSE CONCAT(COUNT(f.noFic), ' fiches à régler')
       END paiement
FROM Clients c LEFT OUTER JOIN FichesRE f ON c.noCli = f.noCli
GROUP BY c.noCli, c.nom, c.prenom;

-- 16. Recherche si des fiches de location sont en cours depuis plus de deux semaines.
--    si oui affichage du nom et du prénom des clients avec la durée en jour de la location.
--    sinon affichage d'un message indiquant qu'aucune location n'est en cours depuis plus de 2 semaines.
/* Résultat attendu :
nom                            prenom                         duréeEnJours
------------------------------ ------------------------------ ------------
FERDINAND                      François                       21
DUPOND                         Camille                        20
ou bien
Il n'y a pas de location en cours depuis plus de 2 semaines
*/
IF EXISTS(SELECT * FROM Fiches WHERE etat = 'EC' AND DATEADD(DAY, 14, dateCrea) < GETDATE())
BEGIN
	SELECT nom, prenom, DATEDIFF(DAY, dateCrea, GETDATE()) duréeEnJours
	FROM Clients c INNER JOIN Fiches f ON c.noCli = f.noCli
	WHERE etat = 'EC' AND DATEADD(DAY, 14, dateCrea) < GETDATE()
END
ELSE
	PRINT 'Il n''y a pas de location en cours depuis plus de 2 semaines';

-- 17. Afficher les puissances de 2 inférieures à 10 000.
/* Résultat attendu :
1
2
4
8
16
32
64
128
256
512
1024
2048
4096
8192
*/

DECLARE @n INT = 1;
WHILE @n < 10000
BEGIN
	PRINT @n;
	SELECT @n=@n*2;
END

-- 18. Actuellement certains articles sont 9 fois plus cher à la location que les moins cher.
--    Les responsables du magasin souhaitent se rendre compte de ce que donnerait leur nouveaux tarif
--    s'ils réduisaient cet écart à 8 fois. Il ne veulent cependant pas toucher un tarif minimum de 10€.
--    Pour cela, ils réduisent successivement le prix de 10% de tous les articles et ajoute 1 € jusqu'à
--    obtenir l'écart souhaité.
BEGIN TRAN;

SELECT * FROM GrilleTarifs;

WHILE (SELECT MAX(prixJour) / MIN(prixJour) FROM GrilleTarifs) > 8
	UPDATE GrilleTarifs SET prixJour = prixJour*.9+1;

SELECT * FROM GrilleTarifs;

ROLLBACK TRAN;