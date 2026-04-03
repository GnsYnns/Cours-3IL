package fr.eni3il.tp.quelMedecin.bo;
import java.time.LocalDate;
import java.time.format.DateTimeFormatter;
import java.util.Locale;

public class Patient extends Personne {
    private char sexe;
    private long numSecu;
    private LocalDate dateNaissance;
    private String commentaires;

    public Patient(String nom, String prenom, String numeroDeTelephone, char sexe, long numSecu, LocalDate dateNaissance, String commentaires) {
        super(nom, prenom, numeroDeTelephone);
        this.sexe = sexe;
        this.numSecu = numSecu;
        this.dateNaissance = dateNaissance;
        this.commentaires = commentaires;
    }

    public Patient(String nom, String prenom, String numeroDeTelephone, char sexe, long numSecu, LocalDate dateNaissance, String commentaires, Adresse adresse) {
        super(nom, prenom, numeroDeTelephone, adresse);
        this.sexe = sexe;
        this.numSecu = numSecu;
        this.dateNaissance = dateNaissance;
        this.commentaires = commentaires;
    }

    public void afficher() {
        System.out.println(nom + " " + prenom);
        System.out.println("Téléphone : " + numeroDeTelephone);
        System.out.println("Sexe : " + (sexe == 'F' ? "Féminin" : "Masculin"));
        System.out.println("Numéro de Sécurité sociale : " + numSecu);
        
        DateTimeFormatter formatter = DateTimeFormatter.ofPattern("d MMMM yyyy", Locale.FRENCH);
        System.out.println("Date de naissance : " + dateNaissance.format(formatter));
        
        if (commentaires != null && !commentaires.isEmpty()) {
            System.out.println("Commentaires : " + commentaires);
        } else {
            System.out.println("Commentaires : [aucun commentaire]");
        }
        if (adresse != null) {
            System.out.println("Adresse :");
            adresse.afficher();
        }
    }
}
