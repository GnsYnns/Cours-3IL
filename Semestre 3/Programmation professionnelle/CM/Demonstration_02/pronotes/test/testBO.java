package demo02.fr.il3.pronotes.test;

import demo02.fr.il3.pronotes.bo.Promotion;
import demo02.fr.il3.pronotes.bo.Stagiaire;

public class testBO {
    public static void main(String[] args) {
        Promotion promo = new Promotion(3, "HINGE_003");
        Stagiaire s = new Stagiaire(1,"Louis", "Villatte", "mdp1234", promo);
    }
}
