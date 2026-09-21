package Exo_02;

import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.ObjectInputStream;
import java.io.ObjectOutputStream;
import java.net.URISyntaxException;

public class Application {

    public static void main(String[] args) throws URISyntaxException {
        File dossier = new File(new File(Application.class.getProtectionDomain()
                .getCodeSource().getLocation().toURI()),
                Application.class.getPackageName().replace('.', File.separatorChar));
        File fichier = new File(dossier, "poulailler.ser");

        Poulailler poulailler = new Poulailler("3 rue des nuages 44800 Saint-Herblain", 4);
        Poule paulette = new Poule("Paulette", 3, "Paupau", poulailler);
        Poule cocotte = new Poule("Cocotte", 2, "Co", poulailler);

        System.out.println(paulette);
        System.out.println(cocotte);
        System.out.println(poulailler);
        System.out.println("Nombre de poules creees : " + Poule.getNbPoules());

        // Sérialisation
        try (ObjectOutputStream oos = new ObjectOutputStream(new FileOutputStream(fichier))) {
            oos.writeObject(poulailler);
        } catch (IOException e) {
            e.printStackTrace();
        }

        // Désérialisation
        try (ObjectInputStream ois = new ObjectInputStream(new FileInputStream(fichier))) {
            Poulailler lu = (Poulailler) ois.readObject();
            System.out.println(lu);
        } catch (IOException | ClassNotFoundException e) {
            e.printStackTrace();
        }

        System.out.println("Nombre de poules creees : " + Poule.getNbPoules());
    }
}
