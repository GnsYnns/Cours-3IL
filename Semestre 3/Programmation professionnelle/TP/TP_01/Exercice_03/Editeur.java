public class Editeur extends Personne {
    private String nomGroupe;
    private String adresse;

    public Editeur(String nomGroupe, String adresse, String siteWeb) {
        super(siteWeb);
        this.nomGroupe = nomGroupe;
        this.adresse = adresse;
    }

    @Override
    public String toString() {
        return "Editeur [nomGroupe=" + nomGroupe + ", adresse=" + adresse
                + ", toString()=" + super.toString() + "]";
    }
}
