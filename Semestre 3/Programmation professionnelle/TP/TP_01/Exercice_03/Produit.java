import java.text.SimpleDateFormat;
import java.util.Date;
import java.util.Locale;

public abstract class Produit {
    private String titre;
    private Date dateSortie;
    private float prixAchat;
    private Auteur auteur;

    public Produit(String titre, Date dateSortie, float prixAchat, Auteur auteur) {
        this.titre = titre;
        this.dateSortie = dateSortie;
        this.prixAchat = prixAchat;
        this.auteur = auteur;
    }

    public float getPrixVente() {
        return prixAchat + surchargePrixAchat();
    }

    public float getPrixRevendeurIndependant() {
        return prixAchat + surchargePrixAchat() / 2;
    }

    protected abstract float surchargePrixAchat();

    protected float getPrixAchat() {
        return prixAchat;
    }

    @Override
    public String toString() {
        String date = new SimpleDateFormat("dd/MM/yyyy", Locale.FRANCE).format(dateSortie);
        return String.format(Locale.FRANCE,
                "Produit [titre=%s, dateSortie=%s, prixAchat=%.2f, prixVente=%.2f, auteur=%s]",
                titre, date, prixAchat, getPrixVente(), auteur);
    }
}
