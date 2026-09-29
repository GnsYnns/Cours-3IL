package fr.il3.films.ihm;

import java.util.Scanner;

import fr.il3.films.bll.FilmController;
import fr.il3.films.utils.FilmException;

public class Controle {

    private final Affichage affichage;
    private final FilmController controller;

    public Controle(Affichage affichage) {
        this.affichage = affichage;
        controller = FilmController.getInstance();
    }

    public void demarrer() {
        affichage.afficherBienvenue();
        int choix;
        do {
            choix = affichage.afficherMenu();
            try {
                switch (choix) {
                    case 1:
                        affichage.afficherFilms(controller.selectFilm());
                        break;
                    case 2:
                        controller.addFilm(affichage.saisirFilm());
                        break;
                    case 3:
                        affichage.afficherAuRevoir();
                        break;
                    default:
                        affichage.afficherErreur("Choix invalide.");
                }
            } catch (FilmException e) {
                affichage.afficherErreur(e.getMessage());
            }
        } while (choix != 3);
    }

    public static void main(String[] args) {
        try (Scanner scanner = new Scanner(System.in)) {
            new Controle(new Affichage(scanner)).demarrer();
        }
    }
}
