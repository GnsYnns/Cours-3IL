package demo02.fr.il3.pronotes.bo;

public class Stagiaire {
    private int noStagiaire;
    private String prenom;
    private String nom;
    private String motPasse;
    private Promotion promo;

    public Stagiaire(int noStagiaire, String prenom, String nom, String motPasse, Promotion promo) {
        this.noStagiaire = noStagiaire;
        this.prenom = prenom;
        this.nom = nom;
        this.motPasse = motPasse;
        this.promo = promo;
    }
}
