public class adresse {
    String mentionCompl;
    int numero;
    String complNumero;
    String rue;
    int codePostal;
    String ville;

    adresse(String mentionCompl, int numero, String complNumero, String rue, int codePostal, String ville) {
        this.mentionCompl = mentionCompl;
        this.numero = numero;
        this.complNumero = complNumero;
        this.rue = rue;
        this.codePostal = codePostal;
        this.ville = ville;
    }

    adresse(int numero, String complNumero, String rue, int codePostal, String ville) {
        this.mentionCompl = "";
        this.numero = numero;
        this.complNumero = complNumero;
        this.rue = rue;
        this.codePostal = codePostal;
        this.ville = ville;
    }

    void afficher() {
        if (mentionCompl != null && !mentionCompl.isEmpty()) {
            System.out.println(mentionCompl);
        }
        
        if (complNumero != null && !complNumero.isEmpty()) {
            System.out.println(numero + complNumero + " " + rue);
        } else {
            System.out.println(numero + " " + rue);
        }
        
        System.out.println(codePostal + " " + ville);
    }
    
}
