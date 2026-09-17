import java.io.File;
import java.io.FileNotFoundException;
import java.util.Scanner;

public class DemoControlee {
    public static void main(String[] args) {
        File fichier = new File("C:\\Marie\\bidule.txt");
        try {
            Scanner scan = new Scanner(fichier);
        } catch (FileNotFoundException e) {
            System.out.println("Le fichier demandé n'existe pas");
        }
    }
}
