import java.util.ArrayList;
import java.util.List;

public class Etudiant {
    private String nom;
    private List<Integer> notes;

    public Etudiant(String nom) {
        this.nom = nom;
        this.notes = new ArrayList<>();
    }

    public void ajouterNote(int note) {
        if (note < 0 || note > 20) {
            throw new IllegalArgumentException("Note doit être entre 0 et 20");
        }
        notes.add(note);
    }

    public double moyenne() {
        if (notes.isEmpty()) {
            return 0.0;
        }
        int somme = 0;
        for (int n : notes) {
            somme += n;
        }
        return (double) somme / notes.size();
    }

    public String getNom() {
        return nom;
    }
}