package Exo_02;

import java.io.Serializable;
import java.util.ArrayList;
import java.util.List;

public class Poulailler implements Serializable {

    private String addresse;
    private int nbPoulesMax;
    private List<Poule> poules = new ArrayList<>();

    public Poulailler(String addresse, int nbPoulesMax) {
        this.addresse = addresse;
        this.nbPoulesMax = nbPoulesMax;
    }

    public List<Poule> getPoules() {
        return poules;
    }

    public void setAddresse(String addresse) {
        this.addresse = addresse;
    }

    public void ajouterPoule(Poule poule) {
        if (poules.size() < nbPoulesMax) {
            poules.add(poule);
        }
    }

    public void retirerPoule(Poule poule) {
        poules.remove(poule);
    }

    public void setNbPoulesMax(int nbPoulesMax) {
        this.nbPoulesMax = nbPoulesMax;
    }

    public String getAddresse() {
        return addresse;
    }

    public int getNbPoulesMax() {
        return nbPoulesMax;
    }

    @Override
    public String toString() {
        StringBuilder sb = new StringBuilder();
        sb.append("Poulailler{\n");
        sb.append("addresse='").append(addresse).append("'\n");
        sb.append("nbPoulesMax=").append(nbPoulesMax).append("\n");
        sb.append("poules=[\n");
        for (Poule p : poules) {
            sb.append("- ").append(p).append("\n");
        }
        sb.append("]\n}");
        return sb.toString();
    }
}
