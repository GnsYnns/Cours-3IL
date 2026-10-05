package fr.il3.pendu.bll;

import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class HangmanGameTest {
    @Test
    void gagneLorsqueToutesLesLettresSontTrouvees() {
        HangmanGame game = new HangmanGame("java");
        game.tryLetter('j');
        game.tryLetter('a');
        game.tryLetter('v');
        assertTrue(game.isWon());
        assertEquals("j a v a", game.getMaskedWord());
    }

    @Test
    void uneLettreDejaProposeeNeComptePasDeuxFois() {
        HangmanGame game = new HangmanGame("java");
        assertTrue(game.tryLetter('x'));
        assertFalse(game.tryLetter('x'));
        assertEquals(1, game.getErrors());
    }

    @Test
    void perdApresDixErreurs() {
        HangmanGame game = new HangmanGame("java");
        for (char letter : "bcdefghikl".toCharArray()) game.tryLetter(letter);
        assertTrue(game.isLost());
        assertEquals(0, game.getRemainingTries());
    }

    @Test
    void normaliseEtValideLesMots() {
        assertEquals("elephant", WordManager.normaliser(" Éléphant "));
        assertThrows(IllegalArgumentException.class, () -> WordManager.valider("a"));
        assertThrows(IllegalArgumentException.class, () -> WordManager.valider("mot compose"));
    }
}
