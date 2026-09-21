import java.io.BufferedReader;
import java.io.BufferedWriter;
import java.io.File;
import java.io.FileReader;
import java.io.FileWriter;
import java.io.IOException;
import java.net.URISyntaxException;
import java.util.Map;
import java.util.TreeMap;

public class WordCount {

    public static void main(String[] args) throws URISyntaxException {
        // Dossier contenant WordCount.class (fonctionne quel que soit le répertoire courant)
        File dossier = new File(WordCount.class.getProtectionDomain()
                .getCodeSource().getLocation().toURI());
        File fichierEntree = new File(dossier, "kafka.txt");
        File fichierSortie = new File(dossier, "resultat.txt");

        Map<String, Integer> compteur = new TreeMap<>();

        try (BufferedReader reader = new BufferedReader(new FileReader(fichierEntree))) {
            String ligne;
            while ((ligne = reader.readLine()) != null) {
                ligne = ligne.toLowerCase().replaceAll("[\\p{Punct}']", " ");
                for (String mot : ligne.split("\\s+")) {
                    if (mot.matches(".*[a-z].*")) {
                        compteur.merge(mot, 1, Integer::sum);
                    }
                }
            }
        } catch (IOException e) {
            e.printStackTrace();
        }

        try (BufferedWriter writer = new BufferedWriter(new FileWriter(fichierSortie))) {
            for (Map.Entry<String, Integer> entree : compteur.entrySet()) {
                writer.write(entree.getKey() + ", " + entree.getValue());
                writer.newLine();
            }
        } catch (IOException e) {
            e.printStackTrace();
        }
    }
}
