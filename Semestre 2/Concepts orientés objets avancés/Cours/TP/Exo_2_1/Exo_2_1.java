import java.util.*;
import java.util.stream.Collectors;
import java.io.*;
import java.nio.file.*;

public class Exo_2_1 {
    
    private static final Random RANDOM = new Random();

    public static char[] tirerMotAleatoirement(String cheminFichier) {
        try {
            List<String> mots = Files.readAllLines(Paths.get(cheminFichier))
                .stream()
                .map(String::trim)
                .filter(s -> !s.isEmpty())
                .map(String::toUpperCase)
                .toList();
            
            if (mots.isEmpty()) return null;
            
            String motChoisi = mots.get(RANDOM.nextInt(mots.size()));
            return motChoisi.toCharArray();
            
        } catch (IOException e) {
            System.err.println("Erreur lors de la lecture du dictionnaire : " + e.getMessage());
            return null;
        }
    }

    public static char[] melanger(char[] tableau) {
        char[] copie = tableau.clone();
        for (int i = copie.length - 1; i > 0; i--) {
            int j = RANDOM.nextInt(i + 1);
            char temp = copie[i];
            copie[i] = copie[j];
            copie[j] = temp;
        }
        return copie;
    }

    public static void afficher(char[] tableau) {
        System.out.println(new String(tableau));
    }

    public static boolean bonnesLettres(char[] tirage, char[] proposition) {
        if (proposition.length > tirage.length) {
            return false;
        }

        int[] frequences = new int[Character.MAX_VALUE + 1];

        for (char c : tirage) {
            frequences[c]++;
        }

        for (char c : proposition) {
            if (--frequences[c] < 0) {
                return false;
            }
        }

        return true;
    }

    public static boolean dansLeDico(char[] proposition, String cheminFichier) {
        try {
            Set<String> mots = Files.readAllLines(Paths.get(cheminFichier))
                .stream()
                .map(String::trim)
                .filter(s -> !s.isEmpty())
                .map(String::toUpperCase)
                .collect(Collectors.toSet());
            
            return mots.contains(new String(proposition));
            
        } catch (IOException e) {
            System.err.println("Erreur lors de la lecture du dictionnaire : " + e.getMessage());
            return false;
        }
    }

    public static void main(String[] args) {
        char[] cheminFichier = "/home/yannis/Documents/Semestre 2/Concepts orientés objets avancés/Cours/TP/dictionnaire.txt".toCharArray();
        char[] tirageMot = tirerMotAleatoirement(new String(cheminFichier));

        if (tirageMot != null) {
            char[] melange = melanger(tirageMot);
            System.out.println("Voici les lettres tirées: " + new String(melange));

            System.out.print("Votre proposition: ");
            try (Scanner propScanner = new Scanner(System.in)) {
                String proposition = propScanner.nextLine().toUpperCase();
                char[] propositionArray = proposition.toCharArray();
                
                if (bonnesLettres(tirageMot, propositionArray)) {
                    if (dansLeDico(propositionArray, new String(cheminFichier))) {
                        System.out.println("Bravo! Vous avez trouvé le mot: " + proposition);
                    } else {
                        System.out.println("Le mot n'est pas dans le dictionnaire.");
                    }
                } else {
                    System.out.println("Vous n'avez pas utilisé les bonnes lettres.");
                }
            }
            System.out.println("Le mot était: " + new String(tirageMot));
            System.out.println("Merci d'avoir joué!");
        }
    }
}
