USE Location;

-- 19. Afficher la liste des modèles en location
-- (niveau 1)
/* Résultat attendu :
 - Fischer Cruiser
 - Fischer Sporty Crown
 - Fischer RCS Classic GOLD
 - Fischer SOSSkating VASA
 - Fischer RCS CARBOLITE Skating
 - Décathlon Allegre junior 150
 - Fischer mini ski patinette
 - Décathlon Apparition
 - Salomon 24X+Z12
 - Salomon Pro Link Equipe 4S
 - Salomon 3V RACE JR+L10
*/
DECLARE cModeles CURSOR FOR SELECT designation FROM Modeles;
DECLARE @designation VARCHAR(80);
OPEN cModeles;
FETCH NEXT FROM cModeles INTO @designation;
WHILE @@FETCH_STATUS = 0
BEGIN
	PRINT CONCAT(' - ', @designation);
	FETCH NEXT FROM cModeles INTO @designation;
END
CLOSE cModeles;
DEALLOCATE cModeles;

-- 20. Afficher les 3 articles les plus loués (sans gestion des ex-æquo)
-- (niveau 2)
/* Résultat attendu :
1 - A04(6 fois)
2 - P01(6 fois)
3 - S01(6 fois)
*/
DECLARE cLignesFic CURSOR FOR SELECT refart, COUNT(*), ROW_NUMBER() OVER(ORDER BY COUNT(*) DESC)
                              FROM LignesFic
							  GROUP BY refart
							  ORDER BY COUNT(*) DESC
							  OFFSET 0 ROW FETCH NEXT 3 ROWS ONLY;
DECLARE @refArt CHAR(3);
DECLARE @nbLoc INT;
DECLARE @numLigne BIGINT;
OPEN cLignesFic;
FETCH NEXT FROM cLignesFic INTO @refArt, @nbLoc, @numLigne;
IF @@FETCH_STATUS <> 0
	PRINT 'Aucun article loué !';
WHILE @@FETCH_STATUS = 0
BEGIN
	PRINT CONCAT(@numLigne, ' - ', @refArt, ' (', @nbLoc, ' fois)');
	FETCH NEXT FROM cLignesFic INTO @refArt, @nbLoc, @numLigne;
END
CLOSE cLignesFic;
DEALLOCATE cLignesFic;

-- 21. Afficher les 3 articles les plus loués (avec gestion des ex-æquo)
-- (niveau 3)
/* Résultat attendu :
1 - A04(6 fois)
= - P01(6 fois)
= - S01(6 fois)
 * autre exemple de résultat possible :
1 - A04(7 fois)
= - A11(7 fois)
3 - A02(6 fois)
= - F05(6 fois)
= - P01(6 fois)
= - S01(6 fois)
*/
DECLARE cLignesFic CURSOR FOR SELECT refart, COUNT(*) FROM LignesFic GROUP BY refart ORDER BY COUNT(*) DESC;
DECLARE @refArticle CHAR(3);
DECLARE @nbLocLigne INT;
DECLARE @nbLocPrec INT;
DECLARE @pos INT = 1;
OPEN cLignesFic;
FETCH NEXT FROM cLignesFic INTO @refArticle, @nbLocPrec;
IF @@FETCH_STATUS = 0
BEGIN
	PRINT CONCAT(' 1 - ', @refArticle, '(', @nbLocPrec, ' fois)');
	FETCH NEXT FROM cLignesFic INTO @refArticle, @nbLocLigne;
	IF @@FETCH_STATUS = 0
	BEGIN
		IF @nbLocLigne = @nbLocPrec
			PRINT CONCAT(' = - ', @refArticle, '(', @nbLocLigne, ' fois)');
		ELSE
			PRINT CONCAT(' 2 - ', @refArticle, '(', @nbLocLigne, ' fois)');
		SELECT @nbLocPrec = @nbLocLigne;
		FETCH NEXT FROM cLignesFic INTO @refArticle, @nbLocLigne;
		IF @@FETCH_STATUS = 0 AND @nbLocLigne <> @nbLocPrec
		BEGIN
			PRINT CONCAT(' 3 - ', @refArticle, '(', @nbLocLigne, ' fois)');
			SELECT @nbLocPrec = @nbLocLigne;
			FETCH NEXT FROM cLignesFic INTO @refArticle, @nbLocLigne;
		END
		WHILE @@FETCH_STATUS = 0 AND @nbLocLigne = @nbLocPrec
		BEGIN
			PRINT CONCAT(' = - ', @refArticle, '(', @nbLocLigne, ' fois)');
			SELECT @nbLocPrec = @nbLocLigne;
			FETCH NEXT FROM cLignesFic INTO @refArticle, @nbLocLigne;
		END
	END
END
ELSE
	PRINT 'Aucun article loué !';
CLOSE cLignesFic;
DEALLOCATE cLignesFic;

-- 22. Mettre à jour l'état à SO des fiches actuellement à l'état RE pour lesquelles une date de paiement a été renseignée
-- (niveau 2)
UPDATE Fiches SET etat = 'SO' WHERE datePaye IS NOT NULL AND etat = 'RE';
-- une requête UPDATE est préférable à l'utilisation d'un curseur
-- pour des raisons de facilité d'écriture, de maintenance et de performances

-- 23. Au sein d'une fiche, il se peut que par mégarde les numéro de lignes ne soit pas des nombres consécutifs commençant par 1.
--    Écrire le code nécessaire pour corriger les numéros de lignes incorrects.
-- (niveau 2)
/* Exemple d'ajout de lignes avec des numéro de lignes incorrectes : */
INSERT INTO Fiches(noCli) VALUES(1);
DECLARE @noFiche NUMERIC(6) = @@IDENTITY;
INSERT INTO LignesFic(noFic, noLig, refArt) VALUES(@noFiche, 3, 'A01');
INSERT INTO LignesFic(noFic, noLig, refArt) VALUES(@noFiche, 7, 'A03');
INSERT INTO LignesFic(noFic, noLig, refArt) VALUES(@noFiche, 2, 'A05');
/**/

DECLARE cLignesFic CURSOR FOR SELECT noFic, noLig FROM LignesFic ORDER BY noFic, noLig FOR UPDATE OF noLig;
DECLARE @noFic NUMERIC(6);
DECLARE @noLig NUMERIC(2);
DECLARE @n NUMERIC(2);
OPEN cLignesFic;
FETCH NEXT FROM cLignesFic INTO @noFic, @noLig;
WHILE @@FETCH_STATUS = 0
BEGIN
	SELECT @n=1;
	WHILE @n<@noLig
	BEGIN
		IF NOT EXISTS(SELECT * FROM LignesFic WHERE noFic = @noFic AND noLig = @n)
		BEGIN
			UPDATE LignesFic SET noLig = @n WHERE CURRENT OF cLignesFic;
			SELECT @n=@noLig; -- ou BREAK;
		END
		SELECT @n=@n+1;
	END
	FETCH NEXT FROM cLignesFic INTO @noFic, @noLig;
END
CLOSE cLignesFic;
DEALLOCATE cLignesFic;