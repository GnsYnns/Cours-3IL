package fr.il3.pendu.dal;

import fr.il3.pendu.bo.Score;
import java.sql.SQLException;
import java.util.List;

public interface ScoreDAO {
    void insert(int userId, String word, boolean won, int errors) throws SQLException;
    List<Score> findLeaderboard() throws SQLException;
    List<Score> findByUserId(int userId) throws SQLException;
}
