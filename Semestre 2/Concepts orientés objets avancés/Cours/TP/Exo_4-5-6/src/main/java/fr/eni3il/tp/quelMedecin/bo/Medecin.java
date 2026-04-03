package fr.eni3il.tp.quelMedecin.bo;
import java.time.LocalTime;

public abstract class Medecin extends Personne {
    protected int tarif;
    public Creneau[] creneaux = new Creneau[15];
    protected int nbCreneaux = 0;

    public Medecin(String nom, String prenom, String numeroDeTelephone) {
        super(nom, prenom, numeroDeTelephone);
    }

    public Medecin(String nom, String prenom, String numeroDeTelephone, Adresse adresse) {
        super(nom, prenom, numeroDeTelephone, adresse);
    }

    public int getTarif() {
        return tarif;
    }

    public void setTarif(int tarif) {
        this.tarif = tarif;
    }

    public void ajouterCreneau(LocalTime heureDebut, int duree) {
        if (nbCreneaux < 15) {
            creneaux[nbCreneaux] = new Creneau(heureDebut, duree, this);
            nbCreneaux++;
        }
    }

    @Override
    public void afficher() {
        System.out.println(nom + " " + prenom);
        System.out.println("Téléphone : " + numeroDeTelephone);
        System.out.println("Tarif : " + tarif + "€");
        if (adresse != null) {
            System.out.println("Adresse :");
            adresse.afficher();
        }
        if (nbCreneaux > 0) {
            System.out.println("Créneaux :");
            for (int i = 0; i < nbCreneaux; i++) {
                creneaux[i].afficher();
            }
        }
    }
}
