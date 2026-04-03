package fr.eni3il.tp.quelMedecin.test;

import fr.eni3il.tp.quelMedecin.bo.MedecinGeneraliste;

public class TestMedecin {
    public static void main(String[] args) {
        System.out.println("__________________________ Médecins ______________________________");
        
        MedecinGeneraliste medecin1 = new MedecinGeneraliste("MALALANICHE", "Mélanie", "02.28.03.17.28");
        medecin1.afficher();
        System.out.println("------------------------------------------------------------------");
        
        MedecinGeneraliste medecin2 = new MedecinGeneraliste("BOSAPIN", "Edmond", "+33 2 17 18 19 20");
        medecin2.afficher();
        System.out.println("------------------------------------------------------------------");
        
        MedecinGeneraliste medecin3 = new MedecinGeneraliste("TABLE", "Djémila", "03-04-05-06-07");
        medecin3.afficher();
        
        System.out.println("--------------- Changement du numéro de ce médecin ---------------");
        medecin3.setNumeroDeTelephone("07-06-05-04-03");
        System.out.println("Nouveau numéro du Dr " + medecin3.getNom() + " : " + medecin3.getNumeroDeTelephone());
        
        System.out.println("-------------- Changement du prix de la consultation -------------");
        medecin1.setTarif(30);
        medecin1.afficher();
        System.out.println("------------------------------------------------------------------");
        medecin2.afficher();
        System.out.println("------------------------------------------------------------------");
        medecin3.afficher();
    }
}
