package fr.il3.pendu.bll;

import java.util.LinkedHashSet;
import java.util.Set;

public class HangmanGame {
    public static final int MAX_ERRORS = 10;
    private final String word;
    private final Set<Character> tried = new LinkedHashSet<>();
    private int errors;

    public HangmanGame(String word) {
        this.word = WordManager.normaliser(word);
        WordManager.valider(this.word);
    }

    public boolean tryLetter(char input) {
        char letter = Character.toLowerCase(input);
        if (letter < 'a' || letter > 'z' || !tried.add(letter) || isFinished()) return false;
        if (word.indexOf(letter) < 0) errors++;
        return true;
    }

    public String getMaskedWord() {
        StringBuilder result = new StringBuilder();
        for (char letter : word.toCharArray()) result.append(tried.contains(letter) ? letter : '_').append(' ');
        return result.toString().trim();
    }

    public Set<Character> getTried() { return Set.copyOf(tried); }
    public int getErrors() { return errors; }
    public int getRemainingTries() { return MAX_ERRORS - errors; }
    public boolean isWon() { return word.chars().allMatch(c -> tried.contains((char) c)); }
    public boolean isLost() { return errors >= MAX_ERRORS; }
    public boolean isFinished() { return isWon() || isLost(); }
    public String getWord() { return word; }
}
