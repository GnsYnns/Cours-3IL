package fr.eni3il.tp.quelMedecin.bo;
import java.time.LocalTime;
import java.time.format.DateTimeFormatter;

public class Creneau {
    private LocalTime heureDebut;
    private int duree;
    private Medecin medecin;

    public Creneau(LocalTime heureDebut, int duree, Medecin medecin) {
        this.heureDebut = heureDebut;
        this.duree = duree;
        this.medecin = medecin;
    }

    public LocalTime getHeureDebut() {
        return heureDebut;
    }

    public int getDuree() {
        return duree;
    }

    public Medecin getMedecin() {
        return medecin;
    }

    public void afficher() {
        DateTimeFormatter formatter = DateTimeFormatter.ofPattern("HH:mm");
        LocalTime heureFin = heureDebut.plusMinutes(duree);
        System.out.println(heureDebut.format(formatter) + " - " + heureFin.format(formatter) + " (" + duree + " minutes)");
    }
}
