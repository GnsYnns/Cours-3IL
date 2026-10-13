package fr.il3.pendu.bll;

import fr.il3.pendu.bo.Score;
import fr.il3.pendu.dal.ScoreDAO;
import fr.il3.pendu.dal.jdbc.ScoreDAOJdbcImpl;
import java.sql.SQLException;
import java.util.List;

public final class ScoreManager {
    private static ScoreManager instance;
    private final ScoreDAO dao;

    private ScoreManager(ScoreDAO dao) { this.dao = dao; }

    public static synchronized ScoreManager getInstance() {
        if (instance == null) instance = new ScoreManager(new ScoreDAOJdbcImpl());
        return instance;
    }

    public void enregistrer(int userId, String word, boolean won, int errors) throws SQLException {
        dao.insert(userId, word, won, errors);
    }

    public List<Score> classement() throws SQLException {
        return dao.findLeaderboard();
    }

    public List<Score> historique(int userId) throws SQLException {
        return dao.findByUserId(userId);
    }
}
