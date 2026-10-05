package fr.il3.pendu.dal.jdbc;

import fr.il3.films.dal.jdbc.Connexion;
import fr.il3.pendu.bo.Word;
import fr.il3.pendu.dal.WordDAO;
import java.sql.Connection;
import java.sql.PreparedStatement;
import java.sql.ResultSet;
import java.sql.SQLException;
import java.sql.Statement;
import java.util.ArrayList;
import java.util.List;
import java.util.Optional;

public class WordDAOJdbcImpl implements WordDAO {
    @Override
    public Optional<Word> findRandom(boolean includeUserWords) throws SQLException {
        String sql = "SELECT TOP 1 word, user_added FROM Words " + (includeUserWords ? "" : "WHERE user_added = 0 ") + "ORDER BY NEWID()";
        try (Connection connexion = Connexion.ouvrir(); Statement requete = connexion.createStatement(); ResultSet resultat = requete.executeQuery(sql)) {
            return resultat.next() ? Optional.of(lire(resultat)) : Optional.empty();
        }
    }

    @Override
    public List<Word> findAll() throws SQLException {
        List<Word> mots = new ArrayList<>();
        try (Connection connexion = Connexion.ouvrir(); Statement requete = connexion.createStatement(); ResultSet resultat = requete.executeQuery("SELECT word, user_added FROM Words ORDER BY word")) {
            while (resultat.next()) mots.add(lire(resultat));
        }
        return mots;
    }

    @Override
    public void insert(Word word) throws SQLException {
        try (Connection connexion = Connexion.ouvrir(); PreparedStatement requete = connexion.prepareStatement("INSERT INTO Words(word, user_added) VALUES (?, ?)")) {
            requete.setString(1, word.getValue());
            requete.setBoolean(2, word.isUserAdded());
            requete.executeUpdate();
        }
    }

    @Override
    public void delete(String value) throws SQLException {
        try (Connection connexion = Connexion.ouvrir(); PreparedStatement requete = connexion.prepareStatement("DELETE FROM Words WHERE word = ?")) {
            requete.setString(1, value);
            requete.executeUpdate();
        }
    }

    private Word lire(ResultSet resultat) throws SQLException {
        return new Word(resultat.getString("word"), resultat.getBoolean("user_added"));
    }
}
