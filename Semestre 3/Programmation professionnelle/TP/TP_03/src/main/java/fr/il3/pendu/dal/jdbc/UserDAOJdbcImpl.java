package fr.il3.pendu.dal.jdbc;

import fr.il3.films.dal.jdbc.Connexion;
import fr.il3.pendu.bo.User;
import fr.il3.pendu.dal.UserDAO;
import java.sql.Connection;
import java.sql.PreparedStatement;
import java.sql.ResultSet;
import java.sql.SQLException;
import java.sql.Statement;
import java.util.Optional;

public class UserDAOJdbcImpl implements UserDAO {

    @Override
    public Optional<User> findByUsernameAndPasswordHash(String username, String passwordHash) throws SQLException {
        String sql = "SELECT id, username FROM Users WHERE username = ? AND password_hash = ?";
        try (Connection connexion = Connexion.ouvrir();
             PreparedStatement requete = connexion.prepareStatement(sql)) {
            requete.setString(1, username);
            requete.setString(2, passwordHash);
            try (ResultSet resultat = requete.executeQuery()) {
                return resultat.next() ? Optional.of(lire(resultat)) : Optional.empty();
            }
        }
    }

    @Override
    public Optional<User> findByUsername(String username) throws SQLException {
        String sql = "SELECT id, username FROM Users WHERE username = ?";
        try (Connection connexion = Connexion.ouvrir();
             PreparedStatement requete = connexion.prepareStatement(sql)) {
            requete.setString(1, username);
            try (ResultSet resultat = requete.executeQuery()) {
                return resultat.next() ? Optional.of(lire(resultat)) : Optional.empty();
            }
        }
    }

    @Override
    public User insert(String username, String passwordHash) throws SQLException {
        String sql = "INSERT INTO Users(username, password_hash) VALUES (?, ?)";
        try (Connection connexion = Connexion.ouvrir();
             PreparedStatement requete = connexion.prepareStatement(sql, Statement.RETURN_GENERATED_KEYS)) {
            requete.setString(1, username);
            requete.setString(2, passwordHash);
            requete.executeUpdate();
            try (ResultSet cles = requete.getGeneratedKeys()) {
                cles.next();
                return new User(cles.getInt(1), username);
            }
        }
    }

    private User lire(ResultSet resultat) throws SQLException {
        return new User(resultat.getInt("id"), resultat.getString("username"));
    }
}
