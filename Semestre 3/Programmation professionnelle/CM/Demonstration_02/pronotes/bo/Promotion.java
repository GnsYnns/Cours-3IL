package demo02.fr.il3.pronotes.bo;

import java.util.ArrayList;
import java.util.List;

public class Promotion {
    private int noPromo;
    private String nomPromo;
    private List<Stagiaire> stagiaires;

    public Promotion(int noPromo, String nomPromo) {
        this.noPromo = noPromo;
        this.nomPromo = nomPromo;
        stagiaires = new ArrayList<>();
    }

    public int getNoPromo() {
        return noPromo;
    }

    public String getNomPromo() {
        return nomPromo;
    }

    public void ajouterStagiaire(Stagiaire stag){
        stagiaires.add(stag);
    }

    public int getNbStagiaires(){
        return stagiaires.size();
    }
}
