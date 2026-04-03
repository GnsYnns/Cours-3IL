package fr.eni3il.tp.quelMedecin3.test;

import fr.eni3il.tp.quelMedecin.bo.Adresse;
import fr.eni3il.tp.quelMedecin.bo.MedecinGeneraliste;
import fr.eni3il.tp.quelMedecin.bo.Patient;
import fr.eni3il.tp.quelMedecin.bo.RendezVous;
import java.time.LocalDate;
import java.time.LocalTime;

public class TestPersonnes {
    public static void main(String[] args) {
        Adresse adresse1 = new Adresse("ZAC du Moulin Neuf", 2, "B", "rue Benjamin Franklin", 44800, "SAINT HERBLAIN");
        Adresse adresse2 = new Adresse(19, "", "avenue Léo Lagrange", 79000, "NIORT");
        
        System.out.println("__________________________ Médecins ______________________________");
        
        MedecinGeneraliste medecin1 = new MedecinGeneraliste("MALALANICHE", "Mélanie", "02.28.03.17.28", adresse1);
        
        medecin1.ajouterCreneau(LocalTime.of(9, 0), 15);
        medecin1.ajouterCreneau(LocalTime.of(9, 15), 15);
        medecin1.ajouterCreneau(LocalTime.of(9, 30), 15);
        medecin1.ajouterCreneau(LocalTime.of(9, 45), 15);
        medecin1.ajouterCreneau(LocalTime.of(10, 30), 15);
        medecin1.ajouterCreneau(LocalTime.of(10, 45), 15);
        medecin1.ajouterCreneau(LocalTime.of(11, 15), 15);
        medecin1.ajouterCreneau(LocalTime.of(11, 30), 15);
        medecin1.ajouterCreneau(LocalTime.of(11, 45), 15);
        medecin1.ajouterCreneau(LocalTime.of(14, 0), 30);
        medecin1.ajouterCreneau(LocalTime.of(14, 30), 30);
        medecin1.ajouterCreneau(LocalTime.of(15, 0), 30);
        medecin1.ajouterCreneau(LocalTime.of(15, 30), 30);
        medecin1.ajouterCreneau(LocalTime.of(16, 0), 30);
        medecin1.ajouterCreneau(LocalTime.of(16, 30), 30);
        
        medecin1.afficher();
        
        System.out.println("__________________________________________________________________");
        System.out.println("__________________________ Rendez-Vous ___________________________");
        
        Patient patient3 = new Patient("PAMAMOBE", "Adhémar", "0753428619", 'M', 192112192020142L, 
                                       LocalDate.of(1992, 11, 21), "", adresse2);
        
        RendezVous rdv = new RendezVous(LocalDate.of(2020, 5, 23), medecin1.creneaux[0], patient3);
        rdv.afficher();
    }
}
