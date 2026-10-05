IF DB_ID('BDD_3IL_FILMS') IS NULL
    CREATE DATABASE BDD_3IL_FILMS;
GO
USE BDD_3IL_FILMS;
GO
IF OBJECT_ID('Films', 'U') IS NULL
BEGIN
    CREATE TABLE Films(
        id INT IDENTITY NOT NULL PRIMARY KEY,
        titre VARCHAR(100) NOT NULL,
        duree INT NOT NULL,
        annee INT NOT NULL,
        realisateur VARCHAR(100) NOT NULL
    );
    INSERT INTO Films(titre, duree, annee, realisateur)
    VALUES ('Le seigneur des anneaux 2', 179, 2002, 'Jackson');
END;
GO
IF OBJECT_ID('Words', 'U') IS NULL
BEGIN
    CREATE TABLE Words(
        word VARCHAR(15) NOT NULL PRIMARY KEY,
        user_added BIT NOT NULL
    );
    INSERT INTO Words(word, user_added) VALUES
        ('ordinateur', 0), ('programmation', 0), ('java', 0),
        ('interface', 0), ('conteneur', 0), ('cinema', 0);
END;
GO
