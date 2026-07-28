USE master;
-- 5.	La création de la base de données
CREATE DATABASE Location;
GO
USE Location;

-- 6.	La création des tables
CREATE TABLE Clients(
	noCli		NUMERIC(6)					CONSTRAINT pk_clients PRIMARY KEY,
	nom			VARCHAR(30)		NOT NULL,
	prenom		VARCHAR(30)		NULL,
	adresse		VARCHAR(120)	NULL,
	cpo			CHAR(5)			NOT NULL	CONSTRAINT ck_clients_cpo CHECK(cpo BETWEEN 1000 AND 95999),
	ville		VARCHAR(80)		NOT NULL	CONSTRAINT df_clients_ville DEFAULT 'Nantes'
);

CREATE TABLE Fiches(
	noFic		NUMERIC(6)		IDENTITY(1001,1)
											CONSTRAINT pk_fiches PRIMARY KEY,
	noCli		NUMERIC(6)		NULL		CONSTRAINT fk_fiches_clients REFERENCES Clients(noCli) ON DELETE SET NULL,
	dateCrea	DATETIME2		NOT NULL	CONSTRAINT df_fiches_dateCrea DEFAULT GETDATE(),
	datePaye	DATETIME2		NULL,
	etat		CHAR(2)			NOT NULL	CONSTRAINT ck_fiches_etat CHECK(etat IN('EC', 'RE', 'SO')) CONSTRAINT df_fiches_etat DEFAULT 'EC',
	CONSTRAINT ck_fiches_dates CHECK(datePaye IS NULL OR datePaye > dateCrea),
	CONSTRAINT ck_fiches_datePayeEtat CHECK(datePaye IS NOT NULL AND etat = 'SO' OR datePaye IS NULL AND etat <> 'SO')
);

CREATE TABLE Gammes(
	codeGam		CHAR(2)						CONSTRAINT pk_gammes PRIMARY KEY,
	libelle		VARCHAR(30)		NOT NULL	CONSTRAINT un_gammes_libelle UNIQUE
);

CREATE TABLE Categories(
	codeCate	CHAR(4)						CONSTRAINT pk_categories PRIMARY KEY,
	libelle		VARCHAR(30)		NOT NULL	CONSTRAINT un_categories_libelle UNIQUE
);

CREATE TABLE GrilleTarifs(
	codeGam		CHAR(2)						CONSTRAINT fk_grilleTarifs_gammes REFERENCES Gammes(codeGam),
	codeCate	CHAR(4)						CONSTRAINT fk_grilleTarifs_categories REFERENCES Categories(codeCate),
	prixJour	NUMERIC(5,2)	NOT NULL	CONSTRAINT ck_grilleTarifs_prixJour CHECK(prixJour >= 0),
	CONSTRAINT pk_grilleTarifs PRIMARY KEY (codeGam, codeCate)
);

CREATE TABLE Modeles(
	noModele	INT				IDENTITY	CONSTRAINT pk_modeles PRIMARY KEY,
	designation	VARCHAR(80)		NOT NULL,
	codeGam		CHAR(2)			NOT NULL,
	codeCate	CHAR(4)			NOT NULL,
	CONSTRAINT fk_modeles_grilleTarifs FOREIGN KEY(codeGam, codeCate) REFERENCES GrilleTarifs(codeGam, codeCate)
);

CREATE TABLE Articles(
	refArt		CHAR(3)						CONSTRAINT pk_articles PRIMARY KEY,
	noModele	INT				NOT NULL	CONSTRAINT fk_articles_modeles REFERENCES Modeles(noModele)
);

CREATE TABLE LignesFic(
	noFic		NUMERIC(6)					CONSTRAINT fk_lignesFic_fiches REFERENCES Fiches(noFic) ON DELETE CASCADE,
	noLig		NUMERIC(2),
	refArt		CHAR(3)			NOT NULL	CONSTRAINT fk_lignesFic_articles REFERENCES Articles(refArt) ON UPDATE CASCADE,
	depart		DATETIME2		NOT NULL	CONSTRAINT df_lignesFic_depart DEFAULT GETDATE(),
	retour		DATETIME2		NULL,
	CONSTRAINT pk_lignesFic PRIMARY KEY(noFic, noLig),
	CONSTRAINT ck_lignesFic_dates CHECK(retour IS NULL OR retour > depart)
);

-- 7.	L’ajout d’une colonne calculée
ALTER TABLE LignesFic ADD duree AS DATEDIFF(DAY, depart, retour)+1;