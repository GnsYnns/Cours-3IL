package Exo_02;

import java.io.Serializable;
import java.util.Objects;

public class Poule implements Serializable {

    private static int nbPoules = 0;

    private int nbOeufsParJours;
    private transient String surnomSecret;
    private String nom;
    private Poulailler poulailler;

    public Poule(String nom, int nbOeufsParJours, String surnomSecret, Poulailler poulailler) {
        this.nom = nom;
        this.nbOeufsParJours = nbOeufsParJours;
        this.surnomSecret = surnomSecret;
        this.poulailler = poulailler;
        nbPoules++;
        poulailler.ajouterPoule(this);
    }

    public static int getNbPoules() {
        return nbPoules;
    }

    public int getNbOeufsParJours() {
        return nbOeufsParJours;
    }

    public void setNbPoules(int nbPoules) {
        Poule.nbPoules = nbPoules;
    }

    public void setNom(String nom) {
        this.nom = nom;
    }

    public void setNbOeufsParJours(int nbOeufsParJours) {
        this.nbOeufsParJours = nbOeufsParJours;
    }

    public void setSurnomSecret(String surnomSecret) {
        this.surnomSecret = surnomSecret;
    }

    public String getSurnomSecret() {
        return surnomSecret;
    }

    public String getNom() {
        return nom;
    }

    public Poulailler getPoulailler() {
        return poulailler;
    }

    public void setPoulailler(Poulailler poulailler) {
        this.poulailler = poulailler;
    }

    @Override
    public String toString() {
        return "Poule{nom='" + nom + "', nbOeufsParJours=" + nbOeufsParJours
                + ", surnomSecret='" + surnomSecret + "'}";
    }

    @Override
    public boolean equals(Object obj) {
        if (this == obj) return true;
        if (!(obj instanceof Poule)) return false;
        Poule autre = (Poule) obj;
        return nbOeufsParJours == autre.nbOeufsParJours
                && Objects.equals(nom, autre.nom)
                && Objects.equals(surnomSecret, autre.surnomSecret);
    }
}
