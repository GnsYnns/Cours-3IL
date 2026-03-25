public class patient {
    String nom;
    String prenom;
    String numeroDeTelephone;
    char sexe;
    long numeroSecuriteSociale;
    java.time.LocalDate dateDeNaissance;
    String commentaires;

    public patient(String nom, String prenom, String numeroDeTelephone, char sexe, long numeroSecuriteSociale, java.time.LocalDate dateDeNaissance, String commentaires) {
        this.nom = nom;
        this.prenom = prenom;
        this.numeroDeTelephone = numeroDeTelephone;
        this.sexe = sexe;
        this.numeroSecuriteSociale = numeroSecuriteSociale;
        this.dateDeNaissance = dateDeNaissance;
        this.commentaires = commentaires;
    }

    public void afficher() {
        System.out.println("Nom: " + nom);
        System.out.println("Prenom: " + prenom);
        System.out.println("Numero de telephone: " + numeroDeTelephone);
        System.out.println("Sexe: " + sexe);
        System.out.println("Numero de securite sociale: " + numeroSecuriteSociale);
        System.out.println("Date de naissance: " + dateDeNaissance);
        if (commentaires != null && !commentaires.isEmpty()) {
            System.out.println("Commentaires: " + commentaires);
        } else {
            System.out.println("Commentaires: [aucun commentaire]");
        }
    }
   
}