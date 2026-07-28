USE Location;

-- 27. La création d’une fiche de location et ses lignes associées
--    Écrivez une procédure AjoutFiche qui prend en paramètre le numéro d’un
--    client et entre un et trois articles. Cette procédure crée une fiche de location
--    et les lignes de location de cette fiche pour les articles empruntés. La date de
--    création de la fiche et du départ des articles est la date du jour.
/* Exemple d'utilisation :
EXEC AjoutFiche 3, 'F50';
EXEC AjoutFiche 4, 'F60', 'P10';
EXEC AjoutFiche 5, 'F05', 'F62', 'F63';
*/
GO
CREATE OR ALTER PROCEDURE AjoutFiche(@noCli NUMERIC(6), @refart1 CHAR(3), @refart2 CHAR(3) = NULL, @refart3 CHAR(3) = NULL) AS
BEGIN
	INSERT INTO Fiches(noCli) VALUES(@noCli);
	DECLARE @noFic NUMERIC(6) = @@IDENTITY;
	INSERT INTO LignesFic(noFic, noLig, refart) VALUES(@noFic, 1, @refart1);
	IF @refart2 IS NOT NULL
		INSERT INTO LignesFic(noFic, noLig, refart) VALUES(@noFic, 2, @refart2);
	IF @refart3 IS NOT NULL
		INSERT INTO LignesFic(noFic, noLig, refart) VALUES(@noFic, 3, @refart3);
END;
GO

EXEC AjoutFiche 3, 'F50';
EXEC AjoutFiche 4, 'F60', 'P10';
EXEC AjoutFiche 5, 'F05', 'F62', 'F63';

-- 28. Le montant d’une fiche
--    Écrivez une fonction MontantFiche qui retourne le montant d’une fiche de
--    location dont le numéro est passé en paramètre.
/* Exemple d'utilisation :
SELECT dbo.MontantFiche(1006) montant;
*/
/* Résultat attendu :
montant
---------------------------------------
570
*/
GO
CREATE OR ALTER FUNCTION MontantFiche(@noFic NUMERIC(6)) RETURNS NUMERIC(6) AS
BEGIN
	DECLARE @montant NUMERIC(6);
	SELECT	@montant=SUM((DATEDIFF(DAY, depart, retour)+1)*prixJour)
	FROM LignesFic l
	INNER JOIN Articles a ON l.refArt = a.refArt
	INNER JOIN Modeles m ON a.noModele = m.noModele
	INNER JOIN GrilleTarifs g ON m.codeCate = g.codeCate AND m.codeGam = m.codeGam
	WHERE noFic = @noFic;
	RETURN @montant;
END;
GO

SELECT dbo.MontantFiche(1006) montant;

-- 29. L'enregistrement du paiement d'une fiche
--    Écrivez une procédure PaiementFiche permettant d’enregistrer le paiement
--    d’une fiche de location dont le numéro est passé en paramètre. Si tout se passe
--    bien, la fiche est mise à jour et un message s’affiche. Si la fiche a déjà été payée
--    ou si elle est encore en cours de location car des articles n’ont pas été restitués,
--    alors un message d’erreur s’affiche et la fiche reste inchangée.
/* Exemple d'utilisation :
EXEC PaiementFiche 1006;
EXEC PaiementFiche 1002;
*/
/* Résultat attendu :
(1 ligne affectée)
Enregistrement du paiement d'un montant de 570 € pour la fiche n°1006 à la date de ce jour
Msg 50201, Niveau 16, État 1, Procédure PaiementFiche, Ligne 4 [Ligne de départ du lot 47]
Le paiement d'une fiche n'est possible que si elle est dans l'état rendue
*/
GO
CREATE OR ALTER PROCEDURE PaiementFiche(@noFic NUMERIC(6)) AS
BEGIN
	IF (SELECT etat FROM fiches WHERE noFic = @noFic) <> 'RE'
		THROW 50201, 'Le paiement d''une fiche n''est possible que si elle est dans l''état rendue', 1;
	UPDATE Fiches SET datePaye = GETDATE(), etat='SO' WHERE noFic = @noFic;
	PRINT CONCAT('Enregistrement du paiement d''un montant de ', dbo.MontantFiche(@noFic), ' € pour la fiche n°', @noFic, ' à la date de ce jour');
END;
GO

EXEC PaiementFiche 1006;
EXEC PaiementFiche 1002;

-- 30. La synthèse des fiches
--    Créez une fonction table SyntheseFiches qui permet de visualiser l’état des
--    fiches, leurs propriétaires et leurs montants.
/* Exemple d'utilisation :
SELECT * FROM dbo.SyntheseFiches();
*/
/* Résultat attendu :
noFic    noCli    nom            prenom        état     montant
-------- -------- -------------- ------------- -------- -----------
1001     14       Boutaud        Sabine        soldée   900
1002     4        Desmoulins     Daniel        en cours 1595
1003     1        Albert         Anatole       soldée   900
1004     6        Ferdinand      François      en cours NULL
1005     3        Dupond         Camille       en cours 870
1006     9        Dupond         Jean          soldée   570
1007     1        Albert         Anatole       en cours 310
1008     2        Bernard        Barnabé       en cours NULL
1009     20       Dubosc         Frank         soldée   430
1010     21       Boon           Dany          rendue   2950
1011     22       Elmaleh        Gad           soldée   1985
1012     23       Dujardin       Jean          soldée   2465
1013     24       Marceau        Sophie        rendue   4190
1014     25       Merad          Kad           soldée   2030
1015     26       Seigner        Mathilde      soldée   2205
1016     27       Reno           Jean          soldée   3335
1017     28       Lanvin         Gérard        soldée   995
1018     29       Tautou         Audrey        rendue   340
1019     30       Cotillard      Marion        soldée   840
1020     31       Duris          Romain        soldée   555
1021     32       Depardieu      Gérard        rendue   100
1022     33       Youn           Michaël       soldée   2900
1023     34       Poelvoorde     Benoît        soldée   1015
1024     35       Paradis        Vanessa       rendue   870
1025     36       Wilson         Lambert       rendue   2160
1026     37       Garcia         José          rendue   1450
1027     38       Luchini        Fabrice       soldée   290
1028     39       Baye           Nathalie      rendue   2110
1029     40       Magimel        Benoît        rendue   365
1030     41       Cluzet         François      soldée   435
1031     42       Frot           Catherine     soldée   720
1032     43       Dupontel       Albert        rendue   610
1033     44       Huppert        Isabelle      soldée   1895
1034     45       Deneuve        Catherine     soldée   460
1035     3        Dupond         Camille       en cours NULL
1036     4        Desmoulins     Daniel        en cours NULL
1037     5        Ernest         Etienne       en cours NULL
1038     3        Dupond         Camille       en cours NULL
1039     4        Desmoulins     Daniel        en cours NULL
1040     5        Ernest         Etienne       en cours NULL
*/
GO
CREATE OR ALTER FUNCTION SyntheseFiches() RETURNS TABLE AS
RETURN (
	SELECT noFic, f.noCli, nom, prenom,
		CASE etat
			WHEN 'EC' THEN 'en cours'
			WHEN 'RE' THEN 'rendue'
			WHEN 'SO' THEN 'soldée'
		END état,
		dbo.MontantFiche(noFic) montant
	FROM fiches f
	INNER JOIN clients c ON f.noCli = c.noCli);
GO

SELECT * FROM dbo.SyntheseFiches();