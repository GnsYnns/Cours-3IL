package fr.eni3il.tp.quelMedecin.bo;

public class Specialiste extends Medecin {
    private String specialite;

    public Specialiste(String nom, String prenom, String numeroDeTelephone, String specialite, int tarif) {
        super(nom, prenom, numeroDeTelephone);
        this.specialite = specialite;
        this.tarif = tarif;
    }

    public Specialiste(String nom, String prenom, String numeroDeTelephone, String specialite, int tarif, Adresse adresse) {
        super(nom, prenom, numeroDeTelephone, adresse);
        this.specialite = specialite;
        this.tarif = tarif;
    }

    @Override
    public void afficher() {
        System.out.println(nom + " " + prenom);
        System.out.println("Téléphone : " + numeroDeTelephone);
        System.out.println("Spécialité : " + specialite);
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
