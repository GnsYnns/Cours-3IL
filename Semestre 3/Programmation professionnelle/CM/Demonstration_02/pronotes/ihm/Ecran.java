package demo02.fr.il3.pronotes.ihm;

import demo02.fr.il3.pronotes.bll.PromotionManager;
import demo02.fr.il3.pronotes.bll.StagiaireManager;
import demo02.fr.il3.pronotes.bo.Promotion;
import demo02.fr.il3.pronotes.bo.Stagiaire;
import demo02.fr.il3.pronotes.exceptions.PromotionException;

import java.util.Scanner;

public class Ecran {
    public static void main(String[] args) {
        PromotionManager pm = PromotionManager.getInstance();

        StagiaireManager sm = StagiaireManager.getStagiaireManager();

        Scanner scan = new Scanner(System.in);
        System.out.println("Saisir le numéro de la promo : ");
        int num = scan.nextInt();
        scan.nextLine();

        System.out.println("Saisir le nom de la promo : ");
        String nom = scan.nextLine();

        Promotion promo = new Promotion(num, nom);
        //Stagiaire s = new Stagiaire(1,"Louis", "Villatte", "mdp1234", promo);



        pm.creerPromotion(promo);
        /*try {
            pm.ajouterStagiaire(promo, s);
        } catch (PromotionException e) {
            System.err.println(e.getMessage());
        }*/
    }
}
