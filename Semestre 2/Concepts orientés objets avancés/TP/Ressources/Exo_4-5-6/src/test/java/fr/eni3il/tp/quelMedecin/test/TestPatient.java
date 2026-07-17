package fr.eni3il.tp.quelMedecin.test;

import fr.eni3il.tp.quelMedecin.bo.Patient;
import java.time.LocalDate;

public class TestPatient {
    public static void main(String[] args) {
        System.out.println("__________________________ Patient _______________________________");
        
        Patient patient1 = new Patient("VAMBUCE", "Hillary", "0123456789", 'F', 287060244010154L, 
                                       LocalDate.of(1987, 6, 2), "Allergie aux arachides");
        patient1.afficher();
        System.out.println("------------------------------------------------------------------");
        
        Patient patient2 = new Patient("PERRET", "Inès", "0698745123", 'F', 245021067034521L, 
                                       LocalDate.of(1945, 2, 10), null);
        patient2.afficher();
        System.out.println("------------------------------------------------------------------");
        
        Patient patient3 = new Patient("PAMAMOBE", "Adhémar", "0753428619", 'M', 192112192020142L, 
                                       LocalDate.of(1992, 11, 21), "");
        patient3.afficher();
    }
}
