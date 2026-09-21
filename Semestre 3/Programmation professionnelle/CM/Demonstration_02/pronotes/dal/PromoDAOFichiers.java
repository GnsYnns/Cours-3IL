package demo02.fr.il3.pronotes.dal;

import demo02.fr.il3.pronotes.bo.Promotion;

import java.io.BufferedWriter;
import java.io.FileWriter;
import java.io.IOException;

public class PromoDAOFichiers implements PromoDAO{
    @Override
    public void enregistrerNouvellePromotion(Promotion p) {

        try(FileWriter fileWriter = new FileWriter("C:\\Users\\mleguilly\\Documents\\Programmation Professionnelle\\test.txt", false);
            BufferedWriter writer = new BufferedWriter(fileWriter);) {
            writer.write(Integer.toString(p.getNoPromo()));
            writer.newLine();
            writer.write(p.getNomPromo());
            System.out.println("Promo créée");
        } catch (IOException e) {
            e.printStackTrace();
        }

    }
}
