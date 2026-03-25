import java.util.*;

public class Exo_3_1 { 
    public static void afficherMois(int annee, int mois) {
        GregorianCalendar gc = new GregorianCalendar(annee, mois-1, 1);
        gc.setFirstDayOfWeek(Calendar.MONDAY);
        System.out.printf("* %s %d *%n", gc.getDisplayName(Calendar.MONTH, Calendar.LONG, Locale.FRENCH), annee);
        System.out.println("Lu Ma Me Je Ve Sa Di");

        int dayOfWeek = gc.get(Calendar.DAY_OF_WEEK);
        int firstDayOfWeek = gc.getFirstDayOfWeek();
        int offset = (dayOfWeek - firstDayOfWeek + 7) % 7;
        for (int i = 0; i < offset; i++) {
            System.out.print("   ");
        }

        int maxDay = gc.getActualMaximum(Calendar.DAY_OF_MONTH);
        for (int day = 1; day <= maxDay; day++) {
            System.out.printf("%02d ", day);
            if ((offset + day) % 7 == 0) {
                System.out.println();
            }
        }
        System.out.println();
    }
    public static void main(String[] args) {
        Scanner scanner = new Scanner(System.in);
        
        // Obtenir le mois et l'année actuels
        GregorianCalendar currentDate = new GregorianCalendar();
        int currentYear = currentDate.get(Calendar.YEAR);
        int currentMonth = currentDate.get(Calendar.MONTH) + 1; // Calendar.MONTH est 0-based
        
        int annee = currentYear;
        int mois = currentMonth;
        
        while (true) {
            // Afficher le calendrier du mois en cours
            afficherMois(annee, mois);
            
            // Afficher le menu
            System.out.println("\n--- MENU ---");
            System.out.println("1. Consulter le calendrier du mois précédent");
            System.out.println("2. Consulter le calendrier du mois suivant");
            System.out.println("3. Consulter un mois et une année de votre choix");
            System.out.println("4. Quitter le programme");
            System.out.print("Votre choix : ");
            
            int choix;
            try {
                choix = scanner.nextInt();
            } catch (InputMismatchException e) {
                System.out.println("Erreur : veuillez entrer un nombre valide.");
                scanner.nextLine(); // Nettoyer le buffer
                continue;
            }
            
            switch (choix) {
                case 1: // Mois précédent
                    mois--;
                    if (mois < 1) {
                        mois = 12;
                        annee--;
                    }
                    break;
                case 2: // Mois suivant
                    mois++;
                    if (mois > 12) {
                        mois = 1;
                        annee++;
                    }
                    break;
                case 3: // Mois et année de choix
                    System.out.print("Entrez l'année (ex: 2026) : ");
                    try {
                        annee = scanner.nextInt();
                        System.out.print("Entrez le mois (1-12) : ");
                        mois = scanner.nextInt();
                        if (mois < 1 || mois > 12) {
                            System.out.println("Erreur : le mois doit être entre 1 et 12.");
                            mois = currentMonth;
                            annee = currentYear;
                        }
                    } catch (InputMismatchException e) {
                        System.out.println("Erreur : entrée invalide.");
                        scanner.nextLine(); // Nettoyer le buffer
                        mois = currentMonth;
                        annee = currentYear;
                    }
                    break;
                case 4: // Quitter
                    System.out.println("Au revoir !");
                    scanner.close();
                    return;
                default:
                    System.out.println("Erreur : choix invalide. Veuillez choisir entre 1 et 4.");
                    break;
            }
            
            System.out.println(); // Ligne vide pour la lisibilité
        }
    }    
}
