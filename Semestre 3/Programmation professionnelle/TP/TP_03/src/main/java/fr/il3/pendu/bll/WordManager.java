package fr.il3.pendu.bll;

import fr.il3.pendu.bo.Word;
import fr.il3.pendu.dal.WordDAO;
import fr.il3.pendu.dal.jdbc.WordDAOJdbcImpl;
import java.sql.SQLException;
import java.text.Normalizer;
import java.util.List;

public final class WordManager {
    private static WordManager instance;
    private final WordDAO dao;

    private WordManager(WordDAO dao) { this.dao = dao; }

    public static synchronized WordManager getInstance() {
        if (instance == null) instance = new WordManager(new WordDAOJdbcImpl());
        return instance;
    }

    public Word choisir(boolean autoriserMotsUtilisateur) throws SQLException {
        return dao.findRandom(autoriserMotsUtilisateur).orElseThrow(() -> new IllegalStateException("Aucun mot disponible."));
    }

    public List<Word> lister() throws SQLException { return dao.findAll(); }

    public void ajouter(String valeur) throws SQLException {
        String mot = normaliser(valeur);
        valider(mot);
        dao.insert(new Word(mot, true));
    }

    public void supprimer(Word mot) throws SQLException {
        if (mot != null) dao.delete(mot.getValue());
    }

    public static String normaliser(String valeur) {
        if (valeur == null) return "";
        return Normalizer.normalize(valeur.trim().toLowerCase(), Normalizer.Form.NFD).replaceAll("\\p{M}", "");
    }

    public static void valider(String mot) {
        if (!mot.matches("[a-z]{2,15}")) throw new IllegalArgumentException("Le mot doit contenir entre 2 et 15 lettres.");
    }
}
