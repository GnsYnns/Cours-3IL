package fr.il3.films.bll;

import java.util.List;

import fr.il3.films.bo.Film;
import fr.il3.films.dal.DAOFactory;
import fr.il3.films.dal.FilmDAO;
import fr.il3.films.utils.FilmException;

public final class FilmController {

    private static final FilmController INSTANCE = new FilmController();

    private final FilmDAO filmDAO;

    private FilmController() {
        filmDAO = DAOFactory.getFilmDAO();
    }

    public static FilmController getInstance() {
        return INSTANCE;
    }

    public List<Film> selectFilm() throws FilmException {
        List<Film> films = filmDAO.selectAll();
        return films.isEmpty() ? null : films;
    }

    public void addFilm(Film film) throws FilmException {
        StringBuilder erreurs = new StringBuilder();
        if (film.getTitre() == null || film.getTitre().isBlank()) {
            erreurs.append("Le titre du film est obligatoire.\n");
        }
        if (film.getRealisateur() == null || film.getRealisateur().isBlank()) {
            erreurs.append("Le réalisateur du film est obligatoire.\n");
        }
        if (film.getAnnee() <= 1800) {
            erreurs.append("L'année du film est invalide.\n");
        }
        if (film.getDuree() <= 0) {
            erreurs.append("La durée du film doit être positive.\n");
        }
        if (erreurs.length() > 0) {
            throw new FilmException(erreurs.toString().stripTrailing());
        }
        filmDAO.addFilm(film);
    }
}
