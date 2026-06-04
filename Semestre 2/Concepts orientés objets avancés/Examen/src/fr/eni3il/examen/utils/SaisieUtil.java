package fr.eni3il.tp.utils;

import java.util.Scanner;

public class SaisieUtil {
    private static final Scanner scanner = new Scanner(System.in);

    // Pour lire une chaîne de caractères (ex: proposition du joueur au Maximot)
    public static String lireChaine(String message) {
        System.out.print(message);
        return scanner.nextLine();
    }

    // Pour lire un mot et le transformer directement en tableau de char (comme demandé dans le TP Maximot)
    public static char[] lireMotMajuscule(String message) {
        System.out.print(message);
        return scanner.nextLine().toUpperCase().toCharArray();
    }

    // Pour lire un entier de manière sécurisée (ex: choix de menu, ligne/colonne au Reversi)
    public static int lireEntier(String message) {
        System.out.print(message);
        while (!scanner.hasNextInt()) {
            System.out.print("Erreur. Veuillez entrer un nombre entier valide : ");
            scanner.next(); // Vide la mauvaise saisie
        }
        int resultat = scanner.nextInt();
        scanner.nextLine(); // Vide le retour à la ligne restant dans le buffer
        return resultat;
    }
}