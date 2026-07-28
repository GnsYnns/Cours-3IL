USE Location;

-- 24. La roulette russe
--    Deux joueurs s'affrontent à la roulette russe. Il y a une seule balle dans l'une des six chambres du barillet.
--    Lorsqu'un joueur est tué une exception est levée
/* Résultat attendu :
Vladimir : clic
Sergueï  : clic
Vladimir : clic
Sergueï  : clic
Vladimir : clic
Sergueï  : clic
Vladimir : clic
Sergueï  : clic
Vladimir : clic
Sergueï  : clic
Vladimir : pan
Msg 50666, Niveau 16, État 1, Ligne 33
Vladimir est mort !
*/
DECLARE @joueur CHAR(8) = 'Vladimir'
WHILE RAND()*6>1
BEGIN
	PRINT CONCAT(@joueur, ' : clic');
	IF @joueur = 'Vladimir'
		SELECT @joueur = 'Sergueï';
	ELSE
		SELECT @joueur = 'Vladimir';
END;
PRINT CONCAT(@joueur, ' : pan');
DECLARE @message CHAR(19) = CONCAT(@joueur, ' est mort !');
THROW 50666, @message, 1;

-- 25. Un client ne peut créer une nouvelle fiche de location que s'il n'a aucune fiche de location qui n'est pas réglée.
--    Effectuer cette vérification avant de créer la nouvelle fiche s'il a le droit.
--    Le message d'erreur doit être multilingue français et anglais.
/* Résultat attendu
Msg 50200, Niveau 16, État 1, Ligne 51
Le client n°4 Daniel Desmoulins ne peut faire une nouvelle location car il a au moins une fiche de location non soldée.
*/
EXEC sp_addmessage 50200, 14, '%s the client #%d cannot make a new rental because he has at least one unsold rental form.', @lang='us_english', @replace='replace';
EXEC sp_addmessage 50200, 14, 'Le client n°%2! %1! ne peut faire une nouvelle location car il a au moins une fiche de location non soldée.', @lang='Français', @replace='replace';
DECLARE @noCli INT = 4;
IF EXISTS(SELECT * FROM fiches WHERE noCli = @noCli AND etat <> 'SO')
BEGIN
	DECLARE @personne VARCHAR(168);
	SELECT @personne=CONCAT(prenom, ' ', nom) FROM Clients WHERE noCli = @noCli;
	DECLARE @m VARCHAR(168) = FORMATMESSAGE(50200, @personne, @noCli);
	THROW 50200, @m, 1;
END
ELSE
	INSERT INTO Fiches(noCli) VALUES(@noCli);

-- 26. Intercepter une erreur pour l'afficher sur plusieurs lignes pour plus de clarté : une ligne pour le message, une pour son numéro, une pour sa criticité et une pour son état
/* Résultat attendu :
(0 lignes affectées)
Message :   Violation de la contrainte PRIMARY KEY « pk_clients ». Impossible d'insérer une clé en double dans l'objet « dbo.Clients ». Valeur de clé dupliquée : (17).
Numéro :    2627
Criticité : 14
État :      1
*/
BEGIN TRY
	INSERT INTO Clients(noCli, nom, cpo) VALUES(17, 'FOUCAULT', 44100);
END TRY
BEGIN CATCH
	PRINT CONCAT('Message :   ', ERROR_MESSAGE());
	PRINT CONCAT('Numéro :    ', ERROR_NUMBER());
	PRINT CONCAT('Criticité : ', ERROR_SEVERITY());
	PRINT CONCAT('État :      ', ERROR_STATE());
END CATCH