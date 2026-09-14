import java.util.Scanner;

public class TestTableau {
    public static void main(String[] args) {
        Scanner scanner = new Scanner(System.in);

        System.out.print("Taille du tableau : ");
        int taille = scanner.nextInt();
        Tableau tableau = new Tableau(taille);

        boolean continuer = true;
        while (continuer) {
            System.out.print("Opération (add, get, find ou quitter) : ");
            String operation = scanner.next().toLowerCase();

            switch (operation) {
                case "add":
                    System.out.print("Valeur à ajouter : ");
                    int valeur = scanner.nextInt();
                    try {
                        tableau.add(valeur);
                        System.out.println("Valeur ajoutée.");
                    } catch (DoubleValueException | ArrayIndexOutOfBoundsException exception) {
                        System.out.println("Erreur : " + exception.getMessage());
                    }
                    break;

                case "get":
                    System.out.print("Index de la valeur : ");
                    int index = scanner.nextInt();
                    try {
                        System.out.println("Valeur : " + tableau.get(index));
                    } catch (EmptyValueException | ArrayIndexOutOfBoundsException exception) {
                        System.out.println("Erreur : " + exception.getMessage());
                    }
                    break;

                case "find":
                    System.out.print("Valeur à rechercher : ");
                    int valeurRecherchee = scanner.nextInt();
                    System.out.println("Valeur présente : " + tableau.find(valeurRecherchee));
                    break;

                case "quitter":
                    continuer = false;
                    break;

                default:
                    System.out.println("Erreur : opération inconnue.");
            }
        }

        scanner.close();
    }
}
