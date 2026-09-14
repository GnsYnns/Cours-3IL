import java.util.Scanner;

public class TestOperation {
    private static final Scanner scanner = new Scanner(System.in);

    public static void main(String[] args) {
        int accumulateur = lireEntier();
        boolean continuer = true;

        while (continuer) {
            System.out.println("opérateur ? (+ - * / % ou q pour quitter)");
            String operateur = scanner.nextLine().trim();

            switch (operateur) {
                case "+":
                    accumulateur = effectuerOperation(accumulateur, operateur);
                    break;
                case "-":
                    accumulateur = effectuerOperation(accumulateur, operateur);
                    break;
                case "*":
                    accumulateur = effectuerOperation(accumulateur, operateur);
                    break;
                case "/":
                    accumulateur = effectuerDivision(accumulateur, false);
                    break;
                case "%":
                    accumulateur = effectuerDivision(accumulateur, true);
                    break;
                case "q":
                    continuer = false;
                    break;
                default:
                    System.out.println("Opérateur inconnu.");
            }
        }

        scanner.close();
    }

    private static int lireEntier() {
        while (true) {
            System.out.println("Saisir un nombre entier :");
            String ligne = scanner.nextLine().trim();

            try {
                long valeur = Long.parseLong(ligne);
                if (valeur < Integer.MIN_VALUE || valeur > Integer.MAX_VALUE) {
                    System.out.println("La valeur saisie dépasse les capacités de cette calculatrice. Réessayez...");
                } else {
                    return (int) valeur;
                }
            } catch (NumberFormatException exception) {
                System.out.println("Saisie incorrecte. Réessayez...");
            }
        }
    }

    private static int effectuerOperation(int a, String operateur) {
        int b = lireEntier();
        int resultat = a;

        try {
            switch (operateur) {
                case "+":
                    resultat = Operation.ajouter(a, b);
                    break;
                case "-":
                    resultat = Operation.soustraire(a, b);
                    break;
                case "*":
                    resultat = Operation.multiplier(a, b);
                    break;
            }
            System.out.println(a + " " + operateur + " " + b + " = " + resultat);
        } catch (DepassementCapaciteException exception) {
            System.out.println(exception.getMessage());
            System.out.println(a);
            resultat = a;
        }

        return resultat;
    }

    private static int effectuerDivision(int a, boolean modulo) {
        int b = lireEntier();

        try {
            int resultat = modulo ? a % b : a / b;
            System.out.println(a + " " + (modulo ? "%" : "/") + " " + b + " = " + resultat);
            return resultat;
        } catch (ArithmeticException exception) {
            System.out.println("La division par zéro n'est pas définie !");
            System.out.println(a);
            return a;
        }
    }
}
