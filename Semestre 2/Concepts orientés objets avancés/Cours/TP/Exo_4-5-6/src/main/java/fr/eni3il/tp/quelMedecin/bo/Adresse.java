package fr.eni3il.tp.quelMedecin.bo;

public class Adresse {
    private String mentionCompl;
    private int numero;
    private String complNumero;
    private String rue;
    private int codePostal;
    private String ville;

    public Adresse(String mentionCompl, int numero, String complNumero, String rue, int codePostal, String ville) {
        this.mentionCompl = mentionCompl;
        this.numero = numero;
        this.complNumero = complNumero;
        this.rue = rue;
        this.codePostal = codePostal;
        this.ville = ville;
    }

    public Adresse(int numero, String complNumero, String rue, int codePostal, String ville) {
        this(null, numero, complNumero, rue, codePostal, ville);
    }

    public void afficher() {
        if (mentionCompl != null && !mentionCompl.isEmpty()) {
            System.out.println(mentionCompl);
        }
        System.out.print(numero);
        if (complNumero != null && !complNumero.isEmpty()) {
            System.out.print(complNumero);
        }
        System.out.println(" " + rue);
        System.out.println(codePostal + " " + ville);
    }
}
