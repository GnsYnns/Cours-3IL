package fr.eni3il.tp.quelMedecin3.test;

import fr.eni3il.tp.quelMedecin.bo.Adresse;
import fr.eni3il.tp.quelMedecin.bo.Patient;
import fr.eni3il.tp.quelMedecin.bo.RendezVous;
import fr.eni3il.tp.quelMedecin.bo.Specialiste;
import java.time.LocalDate;
import java.time.LocalTime;

public class TestSpecialistes {
    public static void main(String[] args) {
        Adresse adresse1 = new Adresse("ZAC du Moulin Neuf", 2, "B", "rue Benjamin Franklin", 44800, "SAINT HERBLAIN");
        Adresse adresse2 = new Adresse(19, "", "avenue Léo Lagrange", 79000, "NIORT");
        
        System.out.println("__________________________________________________________________");
        System.out.println("__________________________ Spécialistes __________________________");
        
        Specialiste specialiste1 = new Specialiste("OCENSEMAIME", "Céline", "0748159263", "ORL", 52, adresse1);
        
        specialiste1.ajouterCreneau(LocalTime.of(14, 0), 20);
        specialiste1.ajouterCreneau(LocalTime.of(14, 20), 20);
        specialiste1.ajouterCreneau(LocalTime.of(14, 40), 20);
        specialiste1.ajouterCreneau(LocalTime.of(15, 0), 20);
        specialiste1.ajouterCreneau(LocalTime.of(15, 20), 20);
        specialiste1.ajouterCreneau(LocalTime.of(15, 40), 20);
        specialiste1.ajouterCreneau(LocalTime.of(16, 0), 20);
        specialiste1.ajouterCreneau(LocalTime.of(16, 20), 20);
        specialiste1.ajouterCreneau(LocalTime.of(16, 40), 20);
        specialiste1.ajouterCreneau(LocalTime.of(17, 0), 20);
        
        specialiste1.afficher();
        
        Patient patient3 = new Patient("PAMAMOBE", "Adhémar", "0753428619", 'M', 192112192020142L, 
                                       LocalDate.of(1992, 11, 21), "", adresse2);
        
        RendezVous rdv = new RendezVous(LocalDate.of(2020, 6, 17), specialiste1.creneaux[4], patient3);
        rdv.afficher();
    }
}
