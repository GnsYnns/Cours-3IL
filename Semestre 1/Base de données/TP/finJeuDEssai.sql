Use Location;

-- Clients

INSERT INTO Clients VALUES(1, 'Albert', 'Anatole', 'Rue des acacias', '61000', 'Amiens');
INSERT INTO Clients VALUES(2, 'Bernard', 'Barnabé', 'Rue du bar', '01000', 'Bourg en Bresse');
INSERT INTO Clients VALUES(3, 'Dupond', 'Camille', 'Rue Crébillon', '44000', DEFAULT);
INSERT INTO Clients VALUES(4, 'Desmoulins', 'Daniel', 'Rue descendante', '21000', 'Dijon');
INSERT INTO Clients VALUES(5, 'Ernest', 'Etienne', 'Rue de l''échafaud', '42000', 'Saint Étienne');
INSERT INTO Clients VALUES(6, 'Ferdinand', 'François', 'Rue de la convention', '44100', DEFAULT);
INSERT INTO Clients VALUES(9, 'Dupond', 'Jean', 'Rue des mimosas', '75018', 'Paris');

-- Fiches

INSERT INTO Fiches VALUES(4, GETDATE()-13, NULL, DEFAULT);
INSERT INTO Fiches VALUES(1, GETDATE()-12, GETDATE()-10, 'SO');
INSERT INTO Fiches VALUES(6, GETDATE()-11, NULL, DEFAULT);
INSERT INTO Fiches VALUES(3, GETDATE()-10, NULL, DEFAULT);
INSERT INTO Fiches VALUES(9, GETDATE()-10, NULL, 'RE');
INSERT INTO Fiches VALUES(1, GETDATE()-3, NULL, DEFAULT);
INSERT INTO Fiches VALUES(2, DEFAULT, NULL, DEFAULT);

-- GrilleTarifs

INSERT INTO GrilleTarifs VALUES('EG', 'MONO', 10);
INSERT INTO GrilleTarifs VALUES('MG', 'MONO', 15);
INSERT INTO GrilleTarifs VALUES('EG', 'SURF', 10);
INSERT INTO GrilleTarifs VALUES('MG', 'SURF', 15);
INSERT INTO GrilleTarifs VALUES('HG', 'SURF', 20);
INSERT INTO GrilleTarifs VALUES('PR', 'SURF', 50);
INSERT INTO GrilleTarifs VALUES('EG', 'PA', 10);
INSERT INTO GrilleTarifs VALUES('MG', 'PA', 15);
INSERT INTO GrilleTarifs VALUES('HG', 'FOA', 30);
INSERT INTO GrilleTarifs VALUES('EG', 'FOP', 15);
INSERT INTO GrilleTarifs VALUES('MG', 'FOP', 20);
INSERT INTO GrilleTarifs VALUES('EG', 'SA', 10);
INSERT INTO GrilleTarifs VALUES('MG', 'SA', 15);
INSERT INTO GrilleTarifs VALUES('HG', 'SA', 30);
INSERT INTO GrilleTarifs VALUES('PR', 'SA', 90);

-- Modeles

INSERT INTO Modeles VALUES('Décathlon Allegre junior 150', 'EG', 'PA');
INSERT INTO Modeles VALUES('Fischer mini ski patinette', 'MG', 'PA');
INSERT INTO Modeles VALUES('Décathlon Apparition', 'EG', 'SURF');
INSERT INTO Modeles VALUES('Salomon 24X+Z12', 'EG', 'SA');
INSERT INTO Modeles VALUES('Salomon Pro Link Equipe 4S', 'PR', 'SA');
INSERT INTO Modeles VALUES('Salomon 3V RACE JR+L10', 'PR', 'SA');

-- Articles

INSERT INTO Articles VALUES('F01', 1);
INSERT INTO Articles VALUES('F02', 1);
INSERT INTO Articles VALUES('F03', 1);
INSERT INTO Articles VALUES('F04', 1);
INSERT INTO Articles VALUES('F10', 2);
INSERT INTO Articles VALUES('F20', 3);
INSERT INTO Articles VALUES('F21', 3);
INSERT INTO Articles VALUES('F22', 3);
INSERT INTO Articles VALUES('F23', 3);
INSERT INTO Articles VALUES('F61', 5);
INSERT INTO Articles VALUES('F62', 5);
INSERT INTO Articles VALUES('F63', 5);
INSERT INTO Articles VALUES('F64', 5);
INSERT INTO Articles VALUES('P01', 6);
INSERT INTO Articles VALUES('P10', 7);
INSERT INTO Articles VALUES('P11', 7);
INSERT INTO Articles VALUES('S01', 8);
INSERT INTO Articles VALUES('S02', 8);
INSERT INTO Articles VALUES('S03', 8);
INSERT INTO Articles VALUES('A01', 9);
INSERT INTO Articles VALUES('A02', 9);
INSERT INTO Articles VALUES('A03', 9);
INSERT INTO Articles VALUES('A04', 9);
INSERT INTO Articles VALUES('A05', 9);
INSERT INTO Articles VALUES('A10', 10);
INSERT INTO Articles VALUES('A11', 10);
INSERT INTO Articles VALUES('A21', 11);

-- LignesFic

INSERT INTO LignesFic VALUES(1002, 1, 'A03', GETDATE()-13, GETDATE()-9);
INSERT INTO LignesFic VALUES(1002, 2, 'A04', GETDATE()-12, GETDATE()-7);
INSERT INTO LignesFic VALUES(1002, 3, 'S03', GETDATE()-8, NULL);
INSERT INTO LignesFic VALUES(1003, 1, 'F50', GETDATE()-12, GETDATE()-10);
INSERT INTO LignesFic VALUES(1003, 2, 'F05', GETDATE()-12, GETDATE()-10);
INSERT INTO LignesFic VALUES(1004, 1, 'P01', GETDATE()-6, NULL);
INSERT INTO LignesFic VALUES(1005, 1, 'F05', GETDATE()-10, GETDATE()-5);
INSERT INTO LignesFic VALUES(1005, 2, 'F10', GETDATE()-5, NULL);
INSERT INTO LignesFic VALUES(1006, 1, 'S01', GETDATE()-10, GETDATE()-9);
INSERT INTO LignesFic VALUES(1006, 2, 'S02', GETDATE()-10, GETDATE()-9);
INSERT INTO LignesFic VALUES(1006, 3, 'S03', GETDATE()-10, GETDATE()-9);
INSERT INTO LignesFic VALUES(1007, 1, 'F50', GETDATE()-3, GETDATE()-2);
INSERT INTO LignesFic VALUES(1007, 2, 'F60', GETDATE()-2, NULL);
INSERT INTO LignesFic VALUES(1007, 3, 'F05', GETDATE()-3, NULL);
INSERT INTO LignesFic VALUES(1007, 4, 'S02', DEFAULT, NULL);
INSERT INTO LignesFic VALUES(1008, 1, 'S01', DEFAULT, NULL);
