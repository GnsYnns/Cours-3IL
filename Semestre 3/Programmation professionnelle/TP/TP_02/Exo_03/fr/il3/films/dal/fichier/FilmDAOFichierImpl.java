package fr.il3.films.dal.fichier;

import java.io.BufferedReader;
import java.io.BufferedWriter;
import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardOpenOption;
import java.util.ArrayList;
import java.util.List;

import fr.il3.films.bo.Film;
import fr.il3.films.dal.FilmDAO;
import fr.il3.films.utils.FilmException;

public class FilmDAOFichierImpl implements FilmDAO {

    private static final Path FICHIER = Path.of("films.txt");

    @Override
    public List<Film> selectAll() throws FilmException {
        List<Film> films = new ArrayList<>();
        if (!Files.exists(FICHIER)) {
            return films;
        }

        try (BufferedReader lecteur = Files.newBufferedReader(FICHIER, StandardCharsets.UTF_8)) {
            String ligne;
            while ((ligne = lecteur.readLine()) != null) {
                if (!ligne.isBlank()) {
                    films.add(creerFilm(ligne));
                }
            }
            return films;
        } catch (IOException | NumberFormatException e) {
            throw new FilmException("Impossible de lire le fichier des films : " + e.getMessage());
        }
    }

    @Override
    public void addFilm(Film film) throws FilmException {
        try (BufferedWriter writer = Files.newBufferedWriter(FICHIER, StandardCharsets.UTF_8,
                StandardOpenOption.CREATE, StandardOpenOption.APPEND)) {
            writer.write(film.getTitre() + "," + film.getAnnee() + ","
                    + film.getRealisateur() + "," + film.getDuree());
            writer.newLine();
        } catch (IOException e) {
            throw new FilmException("Impossible d'ajouter le film au fichier : " + e.getMessage());
        }
    }

    private Film creerFilm(String ligne) throws FilmException {
        String[] informations = ligne.split(",", -1);
        if (informations.length != 4) {
            throw new FilmException("Une ligne du fichier des films est invalide : " + ligne);
        }
        return new Film(informations[0], Integer.parseInt(informations[1]),
                informations[2], Integer.parseInt(informations[3]));
    }
}
