-- 1.	La suppression des données
USE Location;

ALTER TABLE LignesFic DROP CONSTRAINT fk_lignesFic_fiches;
ALTER TABLE Articles DROP CONSTRAINT fk_articles_modeles;

DELETE FROM LignesFic;
TRUNCATE TABLE Fiches;
TRUNCATE TABLE Modeles;
DELETE FROM Articles;
DELETE FROM Clients;
DELETE FROM GrilleTarifs;
DELETE FROM Gammes;
DELETE FROM Categories;

ALTER TABLE LignesFic ADD CONSTRAINT fk_lignesFic_fiches FOREIGN KEY(noFic) REFERENCES Fiches(noFic) ON DELETE CASCADE;
ALTER TABLE Articles ADD CONSTRAINT fk_articles_modeles FOREIGN KEY(noModele) REFERENCES Modeles(noModele);

-- 2.	L’insertion du jeu d’essai

-- Clients

INSERT INTO Clients(noCli, nom, prenom, adresse, cpo, ville) VALUES(14, 'Boutaud', 'Sabine', 'Rue des platanes', '75002', 'Paris');

-- Fiches

INSERT INTO Fiches(noCli, dateCrea, datePaye, etat) VALUES(14, GETDATE()-15, GETDATE()-13, 'SO');

-- Gammes

INSERT INTO Gammes(codeGam, libelle) VALUES('PR', 'Matériel Professionnel');
INSERT INTO Gammes(codeGam, libelle) VALUES('HG', 'Haut de gamme');
INSERT INTO Gammes(codeGam, libelle) VALUES('MG', 'Moyenne gamme');
INSERT INTO Gammes(codeGam, libelle) VALUES('EG', 'Entrée de gamme');

-- Categories

INSERT INTO Categories(codeCate, libelle) VALUES('MONO', 'Monoski');
INSERT INTO Categories(codeCate, libelle) VALUES('SURF', 'Surf');
INSERT INTO Categories(codeCate, libelle) VALUES('PA', 'Patinette');
INSERT INTO Categories(codeCate, libelle) VALUES('FOA', 'Ski de fond alternatif');
INSERT INTO Categories(codeCate, libelle) VALUES('FOP', 'Ski de fond patineur');
INSERT INTO Categories(codeCate, libelle) VALUES('SA', 'Ski alpin');

-- GrilleTarifs

INSERT INTO GrilleTarifs(codeGam, codeCate, prixJour) VALUES('EG', 'FOA', 10);
INSERT INTO GrilleTarifs(codeGam, codeCate, prixJour) VALUES('HG', 'FOP', 30);
INSERT INTO GrilleTarifs(codeGam, codeCate, prixJour) VALUES('PR', 'FOP', 90);
INSERT INTO GrilleTarifs(codeGam, codeCate, prixJour) VALUES('MG', 'FOA', 15);
INSERT INTO GrilleTarifs(codeGam, codeCate, prixJour) VALUES('PR', 'FOA', 90);

-- Modeles

INSERT INTO Modeles(designation, codeGam, codeCate) VALUES('Fischer Cruiser', 'EG', 'FOA');
INSERT INTO Modeles(designation, codeGam, codeCate) VALUES('Fischer Sporty Crown', 'MG', 'FOA');
INSERT INTO Modeles(designation, codeGam, codeCate) VALUES('Fischer RCS Classic GOLD', 'PR', 'FOA');
INSERT INTO Modeles(designation, codeGam, codeCate) VALUES('Fischer SOSSkating VASA', 'HG', 'FOP');
INSERT INTO Modeles(designation, codeGam, codeCate) VALUES('Fischer RCS CARBOLITE Skating', 'PR', 'FOP');

-- Articles

INSERT INTO Articles(refart, noModele) VALUES('F05', 1);
INSERT INTO Articles(refart, noModele) VALUES('F50', 4);
INSERT INTO Articles(refart, noModele) VALUES('F60', 5);

-- LignesFic

INSERT INTO LignesFic(noFic, noLig, refart, depart, retour) VALUES(1001, 1, 'F05', GETDATE()-15, GETDATE()-13);
INSERT INTO LignesFic(noFic, noLig, refart, depart, retour) VALUES(1001, 2, 'F50', GETDATE()-15, GETDATE()-14);
INSERT INTO LignesFic(noFic, noLig, refart, depart, retour) VALUES(1001, 3, 'F60', GETDATE()-13, DATEADD(HH,6,GETDATE()-13));
