package fr.eni3il.tp.utils;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.Paths;
import java.util.ArrayList;
import java.util.List;

public class FichierUtil {

    // Renvoie une liste contenant tous les mots du fichier
    public static List<String> chargerDictionnaire(String cheminFichier) {
        List<String> mots = new ArrayList<>();
        Path path = Paths.get(cheminFichier);
        
        try {
            // Lit toutes les lignes du fichier et les met dans la liste
            mots = Files.readAllLines(path);
        } catch (IOException e) {
            System.err.println("Erreur lors de la lecture du fichier : " + cheminFichier);
            System.err.println(e.getMessage());
        }
        
        return mots;
    }
}