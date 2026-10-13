package fr.il3.pendu.bo;

import java.time.LocalDateTime;

public class Score {
    private final int id;
    private final int userId;
    private final String username;
    private final String word;
    private final boolean won;
    private final int errors;
    private final LocalDateTime playedAt;

    public Score(int id, int userId, String username, String word, boolean won, int errors, LocalDateTime playedAt) {
        this.id = id;
        this.userId = userId;
        this.username = username;
        this.word = word;
        this.won = won;
        this.errors = errors;
        this.playedAt = playedAt;
    }

    public int getId() { return id; }
    public int getUserId() { return userId; }
    public String getUsername() { return username; }
    public String getWord() { return word; }
    public boolean isWon() { return won; }
    public int getErrors() { return errors; }
    public LocalDateTime getPlayedAt() { return playedAt; }

    @Override
    public String toString() {
        return username + " - " + word + " - " + (won ? "Gagné" : "Perdu") + " (" + errors + " erreurs)";
    }
}
