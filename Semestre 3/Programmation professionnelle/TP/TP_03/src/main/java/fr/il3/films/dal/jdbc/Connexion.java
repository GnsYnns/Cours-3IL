package fr.il3.films.dal.jdbc;

import java.sql.Connection;
import java.sql.DriverManager;
import java.sql.SQLException;

public final class Connexion {
    private Connexion() { }

    public static Connection ouvrir() throws SQLException {
        String url = System.getenv().getOrDefault("DB_URL", "jdbc:sqlserver://localhost:1433;databaseName=BDD_3IL_FILMS;encrypt=true;trustServerCertificate=true");
        String utilisateur = System.getenv().getOrDefault("DB_USER", "sa");
        String motDePasse = System.getenv().getOrDefault("DB_PASSWORD", "Tp03_SQL!2026");
        return DriverManager.getConnection(url, utilisateur, motDePasse);
    }
}
