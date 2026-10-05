package fr.il3.films.ihm.javafx;

import fr.il3.films.bll.FilmManager;
import fr.il3.films.bo.Film;
import javafx.application.Application;
import javafx.geometry.Insets;
import javafx.geometry.Pos;
import javafx.scene.Scene;
import javafx.scene.control.Alert;
import javafx.scene.control.Button;
import javafx.scene.control.Label;
import javafx.scene.control.TextField;
import javafx.scene.layout.BorderPane;
import javafx.scene.layout.GridPane;
import javafx.scene.layout.HBox;
import javafx.stage.Stage;
import java.util.ArrayList;
import java.util.List;

public class Ecran extends Application {
    private final FilmManager manager = new FilmManager();
    private final List<Film> films = new ArrayList<>();
    private final TextField titre = new TextField();
    private final TextField duree = new TextField();
    private final TextField annee = new TextField();
    private final TextField realisateur = new TextField();
    private final Label position = new Label();
    private final Button precedent = new Button("Précédent");
    private final Button suivant = new Button("Suivant");
    private final Button supprimer = new Button("Supprimer");
    private int index = -1;
    private boolean nouveau;

    @Override
    public void start(Stage stage) {
        BorderPane racine = new BorderPane();
        racine.setPadding(new Insets(24));
        Label entete = new Label("Gestion des films");
        entete.setStyle("-fx-font-size: 24px; -fx-font-weight: bold;");
        BorderPane.setAlignment(entete, Pos.CENTER);
        racine.setTop(entete);

        GridPane formulaire = new GridPane();
        formulaire.setHgap(12);
        formulaire.setVgap(14);
        formulaire.setPadding(new Insets(30, 10, 25, 10));
        ajouterChamp(formulaire, 0, "Titre", titre);
        ajouterChamp(formulaire, 1, "Durée (minutes)", duree);
        ajouterChamp(formulaire, 2, "Année", annee);
        ajouterChamp(formulaire, 3, "Réalisateur", realisateur);
        racine.setCenter(formulaire);

        Button ajouter = new Button("Nouveau");
        Button sauvegarder = new Button("Sauvegarder");
        HBox navigation = new HBox(10, precedent, position, suivant, ajouter, supprimer, sauvegarder);
        navigation.setAlignment(Pos.CENTER);
        racine.setBottom(navigation);

        precedent.setOnAction(e -> { index--; afficher(); });
        suivant.setOnAction(e -> { index++; afficher(); });
        ajouter.setOnAction(e -> preparerNouveau());
        supprimer.setOnAction(e -> supprimer());
        sauvegarder.setOnAction(e -> sauvegarder());

        stage.setTitle("TP 03 - Gestion de films");
        stage.setScene(new Scene(racine, 680, 390));
        stage.show();
        charger();
    }

    private void ajouterChamp(GridPane grille, int ligne, String libelle, TextField champ) {
        grille.add(new Label(libelle + " :"), 0, ligne);
        champ.setPrefWidth(430);
        grille.add(champ, 1, ligne);
    }

    private void charger() {
        try {
            films.clear();
            films.addAll(manager.lister());
            index = films.isEmpty() ? -1 : 0;
            afficher();
        } catch (Exception e) { erreur(e); }
    }

    private void afficher() {
        nouveau = false;
        if (index < 0 || films.isEmpty()) {
            vider();
        } else {
            Film film = films.get(index);
            titre.setText(film.getTitre());
            duree.setText(String.valueOf(film.getDuree()));
            annee.setText(String.valueOf(film.getAnnee()));
            realisateur.setText(film.getRealisateur());
        }
        actualiserBoutons();
    }

    private void preparerNouveau() {
        nouveau = true;
        vider();
        actualiserBoutons();
        titre.requestFocus();
    }

    private void sauvegarder() {
        try {
            Film film = nouveau ? new Film(titre.getText(), entier(duree, "durée"), entier(annee, "année"), realisateur.getText()) : films.get(index);
            if (!nouveau) {
                film.setTitre(titre.getText());
                film.setDuree(entier(duree, "durée"));
                film.setAnnee(entier(annee, "année"));
                film.setRealisateur(realisateur.getText());
            }
            manager.sauvegarder(film);
            if (nouveau) {
                films.add(film);
                index = films.size() - 1;
            }
            afficher();
        } catch (Exception e) { erreur(e); }
    }

    private void supprimer() {
        if (index < 0) return;
        try {
            manager.supprimer(films.get(index));
            films.remove(index);
            if (films.isEmpty()) index = -1;
            else if (index > 0) index--;
            afficher();
        } catch (Exception e) { erreur(e); }
    }

    private int entier(TextField champ, String nom) {
        try { return Integer.parseInt(champ.getText().trim()); }
        catch (NumberFormatException e) { throw new IllegalArgumentException("La valeur « " + nom + " » doit être un entier."); }
    }

    private void vider() {
        titre.clear(); duree.clear(); annee.clear(); realisateur.clear();
    }

    private void actualiserBoutons() {
        precedent.setDisable(nouveau || index <= 0);
        suivant.setDisable(nouveau || index < 0 || index >= films.size() - 1);
        supprimer.setDisable(nouveau || index < 0);
        position.setText(nouveau ? "Nouveau film" : index < 0 ? "Aucun film" : (index + 1) + " / " + films.size());
    }

    private void erreur(Exception e) {
        new Alert(Alert.AlertType.ERROR, e.getMessage() == null ? e.toString() : e.getMessage()).showAndWait();
    }

    public static void main(String[] args) { launch(args); }
}
