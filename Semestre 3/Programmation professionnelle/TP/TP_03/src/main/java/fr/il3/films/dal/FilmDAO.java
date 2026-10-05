package fr.il3.films.dal;

import fr.il3.films.bo.Film;
import java.sql.SQLException;
import java.util.List;

public interface FilmDAO {
    List<Film> findAll() throws SQLException;
    Film insert(Film film) throws SQLException;
    void update(Film film) throws SQLException;
    void delete(int id) throws SQLException;
}
