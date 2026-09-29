package fr.il3.films.ihm;

import java.util.List;
import java.util.Scanner;

import fr.il3.films.bo.Film;

public class Affichage {

    private final Scanner scanner;

    public Affichage(Scanner scanner) {
        this.scanner = scanner;
    }

    public void afficherBienvenue() {
        System.out.println("***********************************");
        System.out.println("***** APPLICATION FILMOTHEQUE *****");
        System.out.println("***********************************");
    }

    public int afficherMenu() {
        System.out.println("Tapez votre choix, parmi les propositions suivantes :");
        System.out.println("1 - Afficher tous les films");
        System.out.println("2 - Ajouter un nouveau film");
        System.out.println("3 - Quitter l'application");
        return lireEntier();
    }

    public void afficherFilms(List<Film> films) {
        System.out.println("*** Liste des films disponibles ***");
        if (films == null) {
            System.out.println("Aucun film à afficher");
            return;
        }
        for (Film film : films) {
            System.out.println("- " + film);
        }
    }

    public Film saisirFilm() {
        System.out.println("*** Ajouter un film ***");
        System.out.println("Saisir le titre :");
        String titre = scanner.nextLine();
        System.out.println("Saisir la durée :");
        int duree = lireEntier();
        System.out.println("Saisir l'année :");
        int annee = lireEntier();
        System.out.println("Saisir le réalisateur :");
        String realisateur = scanner.nextLine();
        return new Film(titre, annee, realisateur, duree);
    }

    public void afficherErreur(String message) {
        System.out.println("/!\\ " + message);
    }

    public void afficherAuRevoir() {
        System.out.println("***** A bientôt !!! *****");
    }

    private int lireEntier() {
        while (true) {
            try {
                return Integer.parseInt(scanner.nextLine().trim());
            } catch (NumberFormatException e) {
                System.out.println("Veuillez saisir un nombre entier.");
            }
        }
    }
}
