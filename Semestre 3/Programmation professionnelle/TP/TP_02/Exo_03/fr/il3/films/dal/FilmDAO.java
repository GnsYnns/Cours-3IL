package fr.il3.films.dal;

import java.util.List;

import fr.il3.films.bo.Film;
import fr.il3.films.utils.FilmException;

public interface FilmDAO {

    List<Film> selectAll() throws FilmException;

    void addFilm(Film film) throws FilmException;
}
