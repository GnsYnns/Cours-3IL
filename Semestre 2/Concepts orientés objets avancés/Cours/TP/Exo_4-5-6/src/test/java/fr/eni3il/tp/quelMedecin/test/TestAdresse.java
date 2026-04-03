package fr.eni3il.tp.quelMedecin.test;

import fr.eni3il.tp.quelMedecin.bo.Adresse;

public class TestAdresse {
    public static void main(String[] args) {
        System.out.println("__________________________ Adresses ______________________________");
        
        Adresse adresse1 = new Adresse("ZAC du Moulin Neuf", 2, "B", "rue Benjamin Franklin", 44800, "SAINT HERBLAIN");
        adresse1.afficher();
        System.out.println("------------------------------------------------------------------");
        
        Adresse adresse2 = new Adresse(19, "", "avenue Léo Lagrange", 79000, "NIORT");
        adresse2.afficher();
        System.out.println("------------------------------------------------------------------");
        
        Adresse adresse3 = new Adresse(4, "", "Rue des Glatiniers", 2100, "SAINT-QUENTIN");
        adresse3.afficher();
    }
}
