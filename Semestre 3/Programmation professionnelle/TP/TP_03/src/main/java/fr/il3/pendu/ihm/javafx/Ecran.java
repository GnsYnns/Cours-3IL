package fr.il3.pendu.ihm.javafx;

import fr.il3.pendu.bll.HangmanGame;
import fr.il3.pendu.bll.ScoreManager;
import fr.il3.pendu.bll.UserManager;
import fr.il3.pendu.bll.WordManager;
import fr.il3.pendu.bo.Score;
import fr.il3.pendu.bo.User;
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
import javafx.scene.control.PasswordField;
import javafx.scene.control.Tab;
import javafx.scene.control.TabPane;
import javafx.scene.control.TextField;
import javafx.scene.layout.BorderPane;
import javafx.scene.layout.HBox;
import javafx.scene.layout.VBox;
import javafx.stage.Stage;
import java.util.List;
import java.util.stream.Collectors;

public class Ecran extends Application {
    private final WordManager manager = WordManager.getInstance();
    private final UserManager userManager = UserManager.getInstance();
    private final ScoreManager scoreManager = ScoreManager.getInstance();
    private final Label mot = new Label("Cliquez sur Nouvelle partie");
    private final Label etat = new Label("10 erreurs autorisées");
    private final Label lettres = new Label();
    private final TextField saisie = new TextField();
    private final CheckBox tousLesMots = new CheckBox("Autoriser les mots ajoutés");
    private final ListView<Word> liste = new ListView<>();
    private final ListView<String> listeClassement = new ListView<>();
    private final ListView<String> listeHistorique = new ListView<>();
    private final Label utilisateurConnecte = new Label();
    private HangmanGame partie;
    private User currentUser;
    private boolean scoreEnregistre;
    private Stage primaryStage;

    @Override
    public void start(Stage stage) {
        this.primaryStage = stage;
        stage.setTitle("TP 03 - Jeu du pendu");
        afficherConnexion();
    }

    private void afficherConnexion() {
        Label titre = new Label("Jeu du Pendu");
        titre.setStyle("-fx-font-size: 28px; -fx-font-weight: bold;");

        Label sousTitre = new Label("Connectez-vous ou créez un compte");
        sousTitre.setStyle("-fx-font-size: 14px; -fx-text-fill: #666;");

        TextField champNom = new TextField();
        champNom.setPromptText("Nom d'utilisateur");
        champNom.setMaxWidth(250);

        PasswordField champMotDePasse = new PasswordField();
        champMotDePasse.setPromptText("Mot de passe");
        champMotDePasse.setMaxWidth(250);

        Label messageErreur = new Label();
        messageErreur.setStyle("-fx-text-fill: red; -fx-font-size: 12px;");

        Button btnConnexion = new Button("Se connecter");
        Button btnInscription = new Button("Créer un compte");

        btnConnexion.setOnAction(e -> {
            try {
                currentUser = userManager.connexion(champNom.getText(), champMotDePasse.getText());
                afficherJeu();
            } catch (Exception ex) {
                messageErreur.setText(ex.getMessage());
            }
        });

        champMotDePasse.setOnAction(e -> btnConnexion.fire());

        btnInscription.setOnAction(e -> {
            try {
                currentUser = userManager.inscription(champNom.getText(), champMotDePasse.getText());
                afficherJeu();
            } catch (Exception ex) {
                messageErreur.setText(ex.getMessage());
            }
        });

        HBox boutons = new HBox(10, btnConnexion, btnInscription);
        boutons.setAlignment(Pos.CENTER);

        VBox contenu = new VBox(15, titre, sousTitre, champNom, champMotDePasse, messageErreur, boutons);
        contenu.setAlignment(Pos.CENTER);
        contenu.setPadding(new Insets(50));

        primaryStage.setScene(new Scene(contenu, 680, 480));
        primaryStage.show();
    }

    private void afficherJeu() {
        utilisateurConnecte.setText("Connecté : " + currentUser.getUsername());
        utilisateurConnecte.setStyle("-fx-font-size: 12px; -fx-text-fill: #333;");

        Button btnDeconnexion = new Button("Déconnexion");
        btnDeconnexion.setOnAction(e -> {
            currentUser = null;
            partie = null;
            afficherConnexion();
        });

        HBox barreUtilisateur = new HBox(10, utilisateurConnecte, btnDeconnexion);
        barreUtilisateur.setAlignment(Pos.CENTER_RIGHT);
        barreUtilisateur.setPadding(new Insets(5, 10, 5, 10));

        TabPane onglets = new TabPane(creerJeu(), creerDictionnaire(), creerClassement());

        BorderPane racine = new BorderPane();
        racine.setTop(barreUtilisateur);
        racine.setCenter(onglets);

        primaryStage.setScene(new Scene(racine, 680, 520));
        chargerMots();
        chargerClassement();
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

    private Tab creerClassement() {
        Label titreClassement = new Label("Classement general");
        titreClassement.setStyle("-fx-font-size: 18px; -fx-font-weight: bold;");

        Label titreHistorique = new Label("Mon historique");
        titreHistorique.setStyle("-fx-font-size: 18px; -fx-font-weight: bold;");

        Button btnActualiser = new Button("Actualiser");
        btnActualiser.setOnAction(e -> chargerClassement());

        VBox gauche = new VBox(10, titreClassement, listeClassement);
        gauche.setPadding(new Insets(10));
        gauche.setPrefWidth(320);

        VBox droite = new VBox(10, titreHistorique, listeHistorique);
        droite.setPadding(new Insets(10));
        droite.setPrefWidth(320);

        HBox contenu = new HBox(10, gauche, droite);
        contenu.setPadding(new Insets(10));

        VBox racine = new VBox(10, contenu, btnActualiser);
        racine.setAlignment(Pos.CENTER);
        racine.setPadding(new Insets(10));

        Tab tab = new Tab("Classement", racine);
        tab.setClosable(false);
        tab.setOnSelectionChanged(e -> { if (tab.isSelected()) chargerClassement(); });
        return tab;
    }

    private void nouvellePartie() {
        try {
            partie = new HangmanGame(manager.choisir(tousLesMots.isSelected()).getValue());
            scoreEnregistre = false;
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
        if (partie.isFinished() && !scoreEnregistre) {
            scoreEnregistre = true;
            enregistrerScore();
        }
    }

    private void enregistrerScore() {
        try {
            scoreManager.enregistrer(currentUser.getId(), partie.getWord(), partie.isWon(), partie.getErrors());
        } catch (Exception e) { erreur(e); }
    }

    private void chargerMots() {
        try { liste.setItems(FXCollections.observableArrayList(manager.lister())); }
        catch (Exception e) { erreur(e); }
    }

    private void chargerClassement() {
        try {
            List<Score> classement = scoreManager.classement();
            listeClassement.setItems(FXCollections.observableArrayList(
                    classement.stream().map(s -> {
                        int rang = classement.indexOf(s) + 1;
                        return rang + ". " + s.getUsername() + " - " + s.getErrors() + " victoires (" + s.getWord() + ")";
                    }).collect(Collectors.toList())
            ));
            if (currentUser != null) {
                List<Score> historique = scoreManager.historique(currentUser.getId());
                listeHistorique.setItems(FXCollections.observableArrayList(
                        historique.stream().map(s ->
                                s.getWord() + " - " + (s.isWon() ? "Gagné" : "Perdu") + " (" + s.getErrors() + " erreurs) - " + s.getPlayedAt().toLocalDate()
                        ).collect(Collectors.toList())
                ));
            }
        } catch (Exception e) { erreur(e); }
    }

    private void erreur(Exception e) {
        new Alert(Alert.AlertType.ERROR, e.getMessage() == null ? e.toString() : e.getMessage()).showAndWait();
    }

    public static void main(String[] args) { launch(args); }
}
