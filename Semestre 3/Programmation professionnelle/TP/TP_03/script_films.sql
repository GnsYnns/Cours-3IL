CREATE TABLE Films(
	id INT IDENTITY NOT NULL PRIMARY KEY,
	titre VARCHAR(100) NOT NULL,
	duree INT NOT NULL,
	annee INT NOT NULL,
	realisateur VARCHAR(100) NOT NULL
);

Insert into Films(titre, duree, annee, realisateur) values ('Le seigneur des anneaux 2', 179, 2002, 'Jackson');

