package fr.eni3il.tp.quelMedecin2.test;

import fr.eni3il.tp.quelMedecin.bo.Adresse;
import fr.eni3il.tp.quelMedecin.bo.Creneau;
import fr.eni3il.tp.quelMedecin.bo.MedecinGeneraliste;
import java.time.LocalTime;

public class TestCreneau {
    public static void main(String[] args) {
        Adresse adresse1 = new Adresse("ZAC du Moulin Neuf", 2, "B", "rue Benjamin Franklin", 44800, "SAINT HERBLAIN");
        
        MedecinGeneraliste medecin1 = new MedecinGeneraliste("MALALANICHE", "Mélanie", "02.28.03.17.28", adresse1);
        
        medecin1.ajouterCreneau(LocalTime.of(9, 0), 15);
        
        System.out.println("__________________________ Créneaux ______________________________");
        Creneau premierCreneau = medecin1.creneaux[0];
        premierCreneau.afficher();
        System.out.println("Médecin associé à ce créneau : Dr " + premierCreneau.getMedecin().getNom());
        System.out.println("------------------------------------------------------------------");
        
        medecin1.ajouterCreneau(LocalTime.of(9, 15), 15);
        medecin1.ajouterCreneau(LocalTime.of(9, 30), 15);
        medecin1.ajouterCreneau(LocalTime.of(9, 45), 15);
        medecin1.ajouterCreneau(LocalTime.of(10, 30), 15);
        medecin1.ajouterCreneau(LocalTime.of(10, 45), 15);
        medecin1.ajouterCreneau(LocalTime.of(11, 15), 15);
        medecin1.ajouterCreneau(LocalTime.of(11, 30), 15);
        medecin1.ajouterCreneau(LocalTime.of(11, 45), 15);
        
        medecin1.afficher();
        System.out.println("------------------------------------------------------------------");
        
        medecin1.ajouterCreneau(LocalTime.of(14, 0), 30);
        medecin1.ajouterCreneau(LocalTime.of(14, 30), 30);
        medecin1.ajouterCreneau(LocalTime.of(15, 0), 30);
        medecin1.ajouterCreneau(LocalTime.of(15, 30), 30);
        medecin1.ajouterCreneau(LocalTime.of(16, 0), 30);
        medecin1.ajouterCreneau(LocalTime.of(16, 30), 30);
        
        medecin1.afficher();
    }
}
