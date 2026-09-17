import java.util.Date;

public class Livre extends Produit {
    private Editeur editeur;

    public Livre(String titre, Date dateSortie, float prixAchat, Auteur auteur, Editeur editeur) {
        super(titre, dateSortie, prixAchat, auteur);
        this.editeur = editeur;
    }

    @Override
    protected float surchargePrixAchat() {
        return getPrixAchat() * 0.25f;
    }

    @Override
    public String toString() {
        return super.toString() + "\n\tLivre [editeur=" + editeur + "]";
    }
}
