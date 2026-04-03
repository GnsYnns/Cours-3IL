package fr.eni3il.tp.quelMedecin.bo;

public class MedecinGeneraliste extends Medecin {

    public MedecinGeneraliste(String nom, String prenom, String numeroDeTelephone) {
        super(nom, prenom, numeroDeTelephone);
        this.tarif = 25;
    }

    public MedecinGeneraliste(String nom, String prenom, String numeroDeTelephone, Adresse adresse) {
        super(nom, prenom, numeroDeTelephone, adresse);
        this.tarif = 25;
    }
}
