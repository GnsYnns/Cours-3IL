package fr.il3.films.dal.jdbc;

import fr.il3.films.bo.Film;
import fr.il3.films.dal.FilmDAO;
import java.sql.Connection;
import java.sql.PreparedStatement;
import java.sql.ResultSet;
import java.sql.SQLException;
import java.sql.Statement;
import java.util.ArrayList;
import java.util.List;

public class FilmDAOJdbcImpl implements FilmDAO {
    @Override
    public List<Film> findAll() throws SQLException {
        List<Film> films = new ArrayList<>();
        try (Connection connexion = Connexion.ouvrir();
             Statement requete = connexion.createStatement();
             ResultSet resultat = requete.executeQuery("SELECT id, titre, duree, annee, realisateur FROM Films ORDER BY id")) {
            while (resultat.next()) films.add(lire(resultat));
        }
        return films;
    }

    @Override
    public Film insert(Film film) throws SQLException {
        String sql = "INSERT INTO Films(titre, duree, annee, realisateur) VALUES (?, ?, ?, ?)";
        try (Connection connexion = Connexion.ouvrir();
             PreparedStatement requete = connexion.prepareStatement(sql, Statement.RETURN_GENERATED_KEYS)) {
            remplir(requete, film);
            requete.executeUpdate();
            try (ResultSet cles = requete.getGeneratedKeys()) {
                if (cles.next()) film.setId(cles.getInt(1));
            }
        }
        return film;
    }

    @Override
    public void update(Film film) throws SQLException {
        String sql = "UPDATE Films SET titre = ?, duree = ?, annee = ?, realisateur = ? WHERE id = ?";
        try (Connection connexion = Connexion.ouvrir(); PreparedStatement requete = connexion.prepareStatement(sql)) {
            remplir(requete, film);
            requete.setInt(5, film.getId());
            if (requete.executeUpdate() == 0) throw new SQLException("Film introuvable : " + film.getId());
        }
    }

    @Override
    public void delete(int id) throws SQLException {
        try (Connection connexion = Connexion.ouvrir(); PreparedStatement requete = connexion.prepareStatement("DELETE FROM Films WHERE id = ?")) {
            requete.setInt(1, id);
            requete.executeUpdate();
        }
    }

    private void remplir(PreparedStatement requete, Film film) throws SQLException {
        requete.setString(1, film.getTitre());
        requete.setInt(2, film.getDuree());
        requete.setInt(3, film.getAnnee());
        requete.setString(4, film.getRealisateur());
    }

    private Film lire(ResultSet resultat) throws SQLException {
        return new Film(resultat.getInt("id"), resultat.getString("titre"), resultat.getInt("duree"), resultat.getInt("annee"), resultat.getString("realisateur"));
    }
}
