package fr.il3;

import fr.il3.films.bll.FilmManager;
import fr.il3.films.bo.Film;
import fr.il3.pendu.bll.WordManager;
import fr.il3.pendu.bo.Word;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.condition.EnabledIfEnvironmentVariable;
import java.util.List;
import static org.junit.jupiter.api.Assertions.*;

@EnabledIfEnvironmentVariable(named = "DB_IT", matches = "true")
class JdbcIntegrationTest {
    @Test
    void litFilmsEtMotsDepuisSqlServer() throws Exception {
        List<Film> films = new FilmManager().lister();
        assertFalse(films.isEmpty());
        assertNotNull(WordManager.getInstance().choisir(false));
        assertNotNull(WordManager.getInstance().choisir(true));
    }

    @Test
    void ajoutePuisSupprimeUnMotUtilisateur() throws Exception {
        String valeur = "testconteneur";
        WordManager manager = WordManager.getInstance();
        manager.ajouter(valeur);
        assertTrue(manager.lister().stream().map(Word::getValue).anyMatch(valeur::equals));
        manager.supprimer(new Word(valeur, true));
        assertFalse(manager.lister().stream().map(Word::getValue).anyMatch(valeur::equals));
    }
}
