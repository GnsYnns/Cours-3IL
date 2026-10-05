package fr.il3.pendu.dal;

import fr.il3.pendu.bo.Word;
import java.sql.SQLException;
import java.util.List;
import java.util.Optional;

public interface WordDAO {
    Optional<Word> findRandom(boolean includeUserWords) throws SQLException;
    List<Word> findAll() throws SQLException;
    void insert(Word word) throws SQLException;
    void delete(String value) throws SQLException;
}
