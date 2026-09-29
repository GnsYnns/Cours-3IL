package fr.il3.films.dal;

import fr.il3.films.dal.fichier.FilmDAOFichierImpl;

public final class DAOFactory {

    private DAOFactory() {
    }

    public static FilmDAO getFilmDAO() {
        return new FilmDAOFichierImpl();
    }
}
