package fr.il3.films.bll;

import fr.il3.films.bo.Film;
import fr.il3.films.dal.FilmDAO;
import fr.il3.films.dal.jdbc.FilmDAOJdbcImpl;
import java.sql.SQLException;
import java.time.Year;
import java.util.List;

public class FilmManager {
    private final FilmDAO dao;

    public FilmManager() { this(new FilmDAOJdbcImpl()); }
    public FilmManager(FilmDAO dao) { this.dao = dao; }

    public List<Film> lister() throws SQLException { return dao.findAll(); }

    public Film sauvegarder(Film film) throws SQLException {
        valider(film);
        if (film.getId() == null) return dao.insert(film);
        dao.update(film);
        return film;
    }

    public void supprimer(Film film) throws SQLException {
        if (film != null && film.getId() != null) dao.delete(film.getId());
    }

    public void valider(Film film) {
        if (film.getTitre() == null || film.getTitre().isBlank() || film.getTitre().length() > 100)
            throw new IllegalArgumentException("Le titre doit contenir entre 1 et 100 caractères.");
        if (film.getRealisateur() == null || film.getRealisateur().isBlank() || film.getRealisateur().length() > 100)
            throw new IllegalArgumentException("Le réalisateur doit contenir entre 1 et 100 caractères.");
        if (film.getDuree() <= 0) throw new IllegalArgumentException("La durée doit être positive.");
        if (film.getAnnee() < 1895 || film.getAnnee() > Year.now().getValue() + 5)
            throw new IllegalArgumentException("L'année du film est invalide.");
    }
}
