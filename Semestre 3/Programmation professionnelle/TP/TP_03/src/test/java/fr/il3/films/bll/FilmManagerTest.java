package fr.il3.films.bll;

import fr.il3.films.bo.Film;
import fr.il3.films.dal.FilmDAO;
import org.junit.jupiter.api.Test;
import java.sql.SQLException;
import java.util.ArrayList;
import java.util.List;
import static org.junit.jupiter.api.Assertions.*;

class FilmManagerTest {
    @Test
    void creePuisModifieUnFilmValide() throws SQLException {
        InMemoryDAO dao = new InMemoryDAO();
        FilmManager manager = new FilmManager(dao);
        Film film = manager.sauvegarder(new Film("Matrix", 136, 1999, "Wachowski"));
        assertNotNull(film.getId());
        film.setDuree(137);
        manager.sauvegarder(film);
        assertEquals(137, dao.findAll().getFirst().getDuree());
    }

    @Test
    void refuseLesDonneesInvalides() {
        FilmManager manager = new FilmManager(new InMemoryDAO());
        assertThrows(IllegalArgumentException.class, () -> manager.valider(new Film("", 0, 1800, "")));
    }

    private static class InMemoryDAO implements FilmDAO {
        private final List<Film> films = new ArrayList<>();
        private int sequence = 1;
        public List<Film> findAll() { return films; }
        public Film insert(Film film) { film.setId(sequence++); films.add(film); return film; }
        public void update(Film film) { }
        public void delete(int id) { films.removeIf(film -> film.getId() == id); }
    }
}
