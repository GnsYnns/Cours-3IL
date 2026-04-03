package fr.eni3il.tp.quelMedecin2.test;

import fr.eni3il.tp.quelMedecin.bo.Adresse;
import fr.eni3il.tp.quelMedecin.bo.MedecinGeneraliste;
import fr.eni3il.tp.quelMedecin.bo.Patient;
import java.time.LocalDate;

public class TestAssoAdresse {
    public static void main(String[] args) {
        Adresse adresse1 = new Adresse("ZAC du Moulin Neuf", 2, "B", "rue Benjamin Franklin", 44800, "SAINT HERBLAIN");
        Adresse adresse2 = new Adresse(19, "", "avenue Léo Lagrange", 79000, "NIORT");
        Adresse adresse3 = new Adresse(4, "", "Rue des Glatiniers", 2100, "SAINT-QUENTIN");
        
        System.out.println("__________________________ Médecins ______________________________");
        
        MedecinGeneraliste medecin1 = new MedecinGeneraliste("MALALANICHE", "Mélanie", "02.28.03.17.28", adresse1);
        medecin1.afficher();
        System.out.println("------------------------------------------------------------------");
        
        MedecinGeneraliste medecin2 = new MedecinGeneraliste("BOSAPIN", "Edmond", "+33 2 17 18 19 20", adresse2);
        medecin2.afficher();
        System.out.println("------------------------------------------------------------------");
        
        MedecinGeneraliste medecin3 = new MedecinGeneraliste("TABLE", "Djémila", "03-04-05-06-07", adresse1);
        medecin3.afficher();
        
        System.out.println("__________________________________________________________________");
        System.out.println("__________________________ Patient _______________________________");
        
        Patient patient1 = new Patient("VAMBUCE", "Hillary", "0123456789", 'F', 287060244010154L, 
                                       LocalDate.of(1987, 6, 2), "Allergie aux arachides", adresse3);
        patient1.afficher();
        System.out.println("------------------------------------------------------------------");
        
        Patient patient2 = new Patient("PERRET", "Inès", "0698745123", 'F', 245021067034521L, 
                                       LocalDate.of(1945, 2, 10), null, adresse2);
        patient2.afficher();
        System.out.println("------------------------------------------------------------------");
        
        Patient patient3 = new Patient("PAMAMOBE", "Adhémar", "0753428619", 'M', 192112192020142L, 
                                       LocalDate.of(1992, 11, 21), "", adresse3);
        patient3.afficher();
    }
}
