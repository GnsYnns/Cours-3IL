package fr.eni3il.tp.quelMedecin.bo;
import java.time.LocalDate;
import java.time.format.DateTimeFormatter;
import java.util.Locale;

public class RendezVous {
    private LocalDate date;
    private Creneau creneau;
    private Patient patient;

    public RendezVous(LocalDate date, Creneau creneau, Patient patient) {
        this.date = date;
        this.creneau = creneau;
        this.patient = patient;
    }

    public void afficher() {
        DateTimeFormatter dateFormatter = DateTimeFormatter.ofPattern("d MMMM yyyy", Locale.FRENCH);
        System.out.print("Rendez-vous du " + date.format(dateFormatter) + " ");
        creneau.afficher();
        System.out.println("avec le Dr " + creneau.getMedecin().getNom());
        System.out.println("pour " + patient.getNom() + " " + patient.getPrenom());
        patient.afficher();
    }
}
