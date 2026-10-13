package fr.il3.pendu.bll;

import fr.il3.pendu.bo.User;
import fr.il3.pendu.dal.UserDAO;
import fr.il3.pendu.dal.jdbc.UserDAOJdbcImpl;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.security.NoSuchAlgorithmException;
import java.sql.SQLException;
import java.util.Optional;

public final class UserManager {
    private static UserManager instance;
    private final UserDAO dao;

    private UserManager(UserDAO dao) { this.dao = dao; }

    public static synchronized UserManager getInstance() {
        if (instance == null) instance = new UserManager(new UserDAOJdbcImpl());
        return instance;
    }

    public User connexion(String username, String password) throws SQLException {
        valider(username, password);
        String hash = hasher(password);
        Optional<User> utilisateur = dao.findByUsernameAndPasswordHash(username.trim(), hash);
        return utilisateur.orElseThrow(() -> new IllegalArgumentException("Nom d'utilisateur ou mot de passe incorrect."));
    }

    public User inscription(String username, String password) throws SQLException {
        valider(username, password);
        String nomUtilisateur = username.trim();
        if (dao.findByUsername(nomUtilisateur).isPresent()) {
            throw new IllegalArgumentException("Ce nom d'utilisateur est déjà pris.");
        }
        String hash = hasher(password);
        return dao.insert(nomUtilisateur, hash);
    }

    private void valider(String username, String password) {
        if (username == null || username.trim().isEmpty()) {
            throw new IllegalArgumentException("Le nom d'utilisateur ne peut pas être vide.");
        }
        if (username.trim().length() > 50) {
            throw new IllegalArgumentException("Le nom d'utilisateur ne peut pas dépasser 50 caractères.");
        }
        if (password == null || password.length() < 4) {
            throw new IllegalArgumentException("Le mot de passe doit contenir au moins 4 caractères.");
        }
    }

    static String hasher(String password) {
        try {
            MessageDigest digest = MessageDigest.getInstance("SHA-256");
            byte[] hash = digest.digest(password.getBytes(StandardCharsets.UTF_8));
            StringBuilder hex = new StringBuilder();
            for (byte b : hash) hex.append(String.format("%02x", b));
            return hex.toString();
        } catch (NoSuchAlgorithmException e) {
            throw new RuntimeException("SHA-256 non disponible", e);
        }
    }
}
