package fr.il3.pendu.dal.jdbc;

import fr.il3.films.dal.jdbc.Connexion;
import fr.il3.pendu.bo.Score;
import fr.il3.pendu.dal.ScoreDAO;
import java.sql.Connection;
import java.sql.PreparedStatement;
import java.sql.ResultSet;
import java.sql.SQLException;
import java.sql.Statement;
import java.time.LocalDateTime;
import java.util.ArrayList;
import java.util.List;

public class ScoreDAOJdbcImpl implements ScoreDAO {

    @Override
    public void insert(int userId, String word, boolean won, int errors) throws SQLException {
        String sql = "INSERT INTO Scores(user_id, word, won, errors) VALUES (?, ?, ?, ?)";
        try (Connection connexion = Connexion.ouvrir();
             PreparedStatement requete = connexion.prepareStatement(sql)) {
            requete.setInt(1, userId);
            requete.setString(2, word);
            requete.setBoolean(3, won);
            requete.setInt(4, errors);
            requete.executeUpdate();
        }
    }

    @Override
    public List<Score> findLeaderboard() throws SQLException {
        String sql = "SELECT u.username, COUNT(*) AS parties, "
                + "SUM(CASE WHEN s.won = 1 THEN 1 ELSE 0 END) AS victoires, "
                + "MIN(CASE WHEN s.won = 1 THEN s.errors ELSE NULL END) AS meilleur_score "
                + "FROM Scores s JOIN Users u ON s.user_id = u.id "
                + "GROUP BY u.username "
                + "ORDER BY victoires DESC, meilleur_score ASC";
        List<Score> resultats = new ArrayList<>();
        try (Connection connexion = Connexion.ouvrir();
             Statement requete = connexion.createStatement();
             ResultSet rs = requete.executeQuery(sql)) {
            while (rs.next()) {
                resultats.add(new Score(
                        0,
                        0,
                        rs.getString("username"),
                        rs.getInt("parties") + " parties",
                        true,
                        rs.getInt("victoires"),
                        null
                ));
            }
        }
        return resultats;
    }

    @Override
    public List<Score> findByUserId(int userId) throws SQLException {
        String sql = "SELECT s.id, s.user_id, u.username, s.word, s.won, s.errors, s.played_at "
                + "FROM Scores s JOIN Users u ON s.user_id = u.id "
                + "WHERE s.user_id = ? ORDER BY s.played_at DESC";
        List<Score> resultats = new ArrayList<>();
        try (Connection connexion = Connexion.ouvrir();
             PreparedStatement requete = connexion.prepareStatement(sql)) {
            requete.setInt(1, userId);
            try (ResultSet rs = requete.executeQuery()) {
                while (rs.next()) {
                    resultats.add(new Score(
                            rs.getInt("id"),
                            rs.getInt("user_id"),
                            rs.getString("username"),
                            rs.getString("word"),
                            rs.getBoolean("won"),
                            rs.getInt("errors"),
                            rs.getTimestamp("played_at").toLocalDateTime()
                    ));
                }
            }
        }
        return resultats;
    }
}
