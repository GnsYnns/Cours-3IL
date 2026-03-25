public class Exo_4_1 { 

    static void afficherToutes(adresse[] adresses) {
        System.out.println("__________________________ Adresses ______________________________");
        
        for (adresse a : adresses) {
            a.afficher();
            System.out.println("------------------------------------------------------------------");
        }
    }
    
    public static void main(String[] args) {
        // Création des adresses avec le format exact demandé
        adresse adresse1 = new adresse("ZAC du Moulin Neuf", 2, "B", "rue Benjamin Franklin", 44800, "SAINT HERBLAIN");
        adresse adresse2 = new adresse(19, "", "avenue Léo Lagrange", 79000, "NIORT");
        adresse adresse3 = new adresse(4, "", "Rue des Glatiniers", 02100, "SAINT-QUENTIN");
        
        // Création du tableau et affichage groupé
        adresse[] toutesLesAdresses = {adresse1, adresse2, adresse3};
        afficherToutes(toutesLesAdresses);
    } 
}
