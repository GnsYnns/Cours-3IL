package fr.il3.pendu.ihm.javafx;

import fr.il3.pendu.bll.HangmanGame;
import fr.il3.pendu.bll.WordManager;
import fr.il3.pendu.bo.Word;
import javafx.application.Application;
import javafx.collections.FXCollections;
import javafx.geometry.Insets;
import javafx.geometry.Pos;
import javafx.scene.Scene;
import javafx.scene.control.Alert;
import javafx.scene.control.Button;
import javafx.scene.control.CheckBox;
import javafx.scene.control.Label;
import javafx.scene.control.ListView;
import javafx.scene.control.Tab;
import javafx.scene.control.TabPane;
import javafx.scene.control.TextField;
import javafx.scene.layout.BorderPane;
import javafx.scene.layout.HBox;
import javafx.scene.layout.VBox;
import javafx.stage.Stage;
import java.util.stream.Collectors;

public class Ecran extends Application {
    private final WordManager manager = WordManager.getInstance();
    private final Label mot = new Label("Cliquez sur Nouvelle partie");
    private final Label etat = new Label("10 erreurs autorisées");
    private final Label lettres = new Label();
    private final TextField saisie = new TextField();
    private final CheckBox tousLesMots = new CheckBox("Autoriser les mots ajoutés");
    private final ListView<Word> liste = new ListView<>();
    private HangmanGame partie;

    @Override
    public void start(Stage stage) {
        TabPane onglets = new TabPane(creerJeu(), creerDictionnaire());
        stage.setTitle("TP 03 - Jeu du pendu");
        stage.setScene(new Scene(onglets, 680, 480));
        stage.show();
        chargerMots();
    }

    private Tab creerJeu() {
        mot.setStyle("-fx-font-size: 30px; -fx-font-family: monospace; -fx-font-weight: bold;");
        etat.setStyle("-fx-font-size: 16px;");
        saisie.setPromptText("Une lettre");
        saisie.setMaxWidth(100);
        Button essayer = new Button("Essayer");
        Button nouvelle = new Button("Nouvelle partie");
        essayer.setOnAction(e -> essayer());
        saisie.setOnAction(e -> essayer());
        nouvelle.setOnAction(e -> nouvellePartie());
        HBox actions = new HBox(10, saisie, essayer, nouvelle);
        actions.setAlignment(Pos.CENTER);
        VBox contenu = new VBox(22, mot, etat, lettres, tousLesMots, actions);
        contenu.setAlignment(Pos.CENTER);
        contenu.setPadding(new Insets(30));
        Tab tab = new Tab("Jouer", contenu);
        tab.setClosable(false);
        return tab;
    }

    private Tab creerDictionnaire() {
        TextField nouveauMot = new TextField();
        nouveauMot.setPromptText("Nouveau mot (2 à 15 lettres)");
        Button ajouter = new Button("Ajouter");
        Button supprimer = new Button("Supprimer la sélection");
        ajouter.setOnAction(e -> {
            try {
                manager.ajouter(nouveauMot.getText());
                nouveauMot.clear();
                chargerMots();
            } catch (Exception exception) { erreur(exception); }
        });
        supprimer.setOnAction(e -> {
            try {
                manager.supprimer(liste.getSelectionModel().getSelectedItem());
                chargerMots();
            } catch (Exception exception) { erreur(exception); }
        });
        BorderPane contenu = new BorderPane(liste);
        contenu.setPadding(new Insets(20));
        HBox actions = new HBox(10, nouveauMot, ajouter, supprimer);
        actions.setPadding(new Insets(15, 0, 0, 0));
        contenu.setBottom(actions);
        Tab tab = new Tab("Dictionnaire", contenu);
        tab.setClosable(false);
        return tab;
    }

    private void nouvellePartie() {
        try {
            partie = new HangmanGame(manager.choisir(tousLesMots.isSelected()).getValue());
            saisie.setDisable(false);
            saisie.requestFocus();
            afficherPartie();
        } catch (Exception e) { erreur(e); }
    }

    private void essayer() {
        String valeur = saisie.getText().trim();
        saisie.clear();
        if (partie == null || valeur.length() != 1 || !Character.isLetter(valeur.charAt(0))) {
            etat.setText("Saisissez une seule lettre.");
            return;
        }
        partie.tryLetter(WordManager.normaliser(valeur).charAt(0));
        afficherPartie();
    }

    private void afficherPartie() {
        mot.setText(partie.isLost() ? partie.getWord() : partie.getMaskedWord());
        lettres.setText("Lettres essayées : " + partie.getTried().stream().sorted().map(String::valueOf).collect(Collectors.joining(", ")));
        if (partie.isWon()) etat.setText("Gagné ! Le mot était « " + partie.getWord() + " ».");
        else if (partie.isLost()) etat.setText("Perdu ! Le mot était « " + partie.getWord() + " ».");
        else etat.setText("Tentatives restantes : " + partie.getRemainingTries());
        saisie.setDisable(partie.isFinished());
    }

    private void chargerMots() {
        try { liste.setItems(FXCollections.observableArrayList(manager.lister())); }
        catch (Exception e) { erreur(e); }
    }

    private void erreur(Exception e) {
        new Alert(Alert.AlertType.ERROR, e.getMessage() == null ? e.toString() : e.getMessage()).showAndWait();
    }

    public static void main(String[] args) { launch(args); }
}
