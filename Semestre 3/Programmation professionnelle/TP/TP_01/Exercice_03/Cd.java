import java.util.Arrays;
import java.util.Date;

public class Cd extends Produit {
    private int indexPiste;
    private final Piste[] pistes = new Piste[15];

    public Cd(String titre, Date dateSortie, float prixAchat, Auteur auteur) {
        super(titre, dateSortie, prixAchat, auteur);
    }

    public void addPiste(int numero, String intitule, int duree) {
        pistes[indexPiste] = new Piste(numero, intitule, duree);
        indexPiste++;
    }

    @Override
    protected float surchargePrixAchat() {
        return getPrixAchat() * 0.20f;
    }

    @Override
    public String toString() {
        String listePistes = indexPiste == 0 ? "null" : Arrays.toString(pistes);
        return super.toString() + "\n\tCd [pistes=" + listePistes + "]";
    }
}
