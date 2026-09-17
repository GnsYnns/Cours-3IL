public class Auteur extends Personne {
    private String nom;
    private String prenom;
    private String twitter;

    public Auteur(String nom, String prenom, String siteWeb) {
        this(nom, prenom, null, siteWeb);
    }

    public Auteur(String nom, String prenom, String twitter, String siteWeb) {
        super(siteWeb);
        this.nom = nom;
        this.prenom = prenom;
        this.twitter = twitter;
    }

    @Override
    public String toString() {
        String compteTwitter = twitter == null ? "" : ", twitter=" + twitter;
        return "Auteur [nom=" + nom + ", prenom=" + prenom + compteTwitter
                + ", toString()=" + super.toString() + "]";
    }
}
