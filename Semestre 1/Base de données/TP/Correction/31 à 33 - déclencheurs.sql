USE Location;

-- 31. Interdire la modification de la désignation ou du numéro d'un modèle d'article
/* Résultat attendu :
Msg 50100, Niveau 16, État 1, Procédure upd_modeles, Ligne 2 [Ligne de départ du lot 13]
Il est interdit de changer le numéro ou la désignation d'un ou de plusieurs modèles
*/
GO
CREATE OR ALTER TRIGGER upd_modeles ON Modeles FOR UPDATE AS
THROW 50100, 'Il est interdit de changer le numéro ou la désignation d''un ou de plusieurs modèles', 1;
GO

UPDATE Modeles SET designation = UPPER(designation);

-- 32. La mise à jour automatique de l’état des fiches
--    Mettez en place un déclencheur de base de données pour mettre à jour l’état
--    d’une fiche à rendue (RE) lorsque le dernier article en location de cette fiche
--    est retourné.
GO
CREATE OR ALTER TRIGGER upd_lignesFic ON LignesFic FOR UPDATE AS
IF UPDATE(retour)
BEGIN
	DECLARE @noFic NUMERIC(6);
	DECLARE @statut CHAR(2);
	DECLARE cMajLF CURSOR FOR SELECT noFic FROM INSERTED WHERE retour IS NOT NULL;
	OPEN cMajLF;
	FETCH cMajLF INTO @noFic;
	WHILE(@@FETCH_STATUS=0)
	BEGIN
		IF (SELECT COUNT(*) FROM lignesFic WHERE noFic=@noFic AND retour IS NULL) = 0
			UPDATE fiches SET etat = 'RE' WHERE noFic=@noFic AND etat='EC';
		FETCH cMajLF INTO @noFic;
	END
	CLOSE cMajLF;
	DEALLOCATE cMajLF;
END;
GO

UPDATE lignesFic SET retour=GETDATE() WHERE noFic = 1002 and noLig = 3;

UPDATE lignesFic SET retour=GETDATE() WHERE noFic = 1007 and noLig = 2;
UPDATE lignesFic SET retour=GETDATE() WHERE noFic = 1007 and noLig = 3;
UPDATE lignesFic SET retour=GETDATE() WHERE noFic = 1007 and noLig = 4;

UPDATE lignesFic SET retour=GETDATE() WHERE noFic = 1012;

SELECT * FROM Fiches;

-- 33. La vérification de la disponibilité des articles pour la location
--    Au moment de la location d’un article, vérifiez que celui-ci n’est pas déjà en
--    location à l’aide d’un déclencheur de base de données.
GO
CREATE OR ALTER TRIGGER ins_lignesFic ON LignesFic FOR INSERT AS
BEGIN
	DECLARE @noFic NUMERIC(6);
	DECLARE @noLig NUMERIC(2);
	DECLARE @refart CHAR(3);
	DECLARE @depart DATETIME2;
	DECLARE @retour DATETIME2;
	DECLARE @message VARCHAR(70);
	DECLARE cInsLF CURSOR FOR SELECT noFic, noLig, refart, depart, COALESCE(retour, GETDATE()) FROM INSERTED;
	OPEN cInsLF;
	FETCH cInsLF INTO @noFic, @noLig, @refart, @depart, @retour;
	WHILE(@@FETCH_STATUS=0)
	BEGIN
		IF EXISTS(SELECT *
			FROM lignesFic
			WHERE (noFic<>@noFic OR noLig<>@noLig)
			AND refart=@refart
			AND (depart > @depart AND depart < @retour
			OR depart<@depart AND (retour IS NULL OR retour>=@depart)))
		BEGIN
			ROLLBACK TRAN;
			SELECT @message=CONCAT('Article ', @refart, ' déjà loué sur la période');
			THROW 50202, @message, 1;
		END
		FETCH cInsLF INTO @noFic, @noLig, @refart, @depart, @retour;
	END
	CLOSE cInsLF;
	DEALLOCATE cInsLF;
END;
GO

INSERT INTO lignesFic(noFic, noLig, refart) VALUES(1008, 2, 'A04');

INSERT INTO lignesFic(noFic, noLig, refart) VALUES(1008, 3, 'F62');
