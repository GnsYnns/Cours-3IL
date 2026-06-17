// Classe représentant un spectacle
class Spectacle {
    private String nom;
    private double prixBillet;

    public Spectacle(String nom, double prixBillet) {
        this.nom = nom;
        this.prixBillet = prixBillet;
    }

    public String getNom() {
        return nom;
    }

    public double getPrixBillet() {
        return prixBillet;
    }
}

// Classe abstraite représentant une réservation
abstract class Reservation {
    protected String nomPersonne;
    protected Spectacle spectacle;

    public Reservation(String nomPersonne, Spectacle spectacle) {
        this.nomPersonne = nomPersonne;
        this.spectacle = spectacle;
    }

    public abstract double calculerPrix();

    public String getNomPersonne() {
        return nomPersonne;
    }

    public Spectacle getSpectacle() {
        return spectacle;
    }

    @Override
    public String toString() {
        return "Réservation de " + nomPersonne + " pour \"" + spectacle.getNom() + "\" - Prix: " + calculerPrix() + "€";
    }
}

// Réservation standard (prix normal)
class ReservationStandard extends Reservation {
    public ReservationStandard(String nomPersonne, Spectacle spectacle) {
        super(nomPersonne, spectacle);
    }

    @Override
    public double calculerPrix() {
        return spectacle.getPrixBillet();
    }
}

// Réservation étudiant (20% de réduction)
class ReservationEtudiant extends Reservation {
    private static final double REDUCTION = 0.20;

    public ReservationEtudiant(String nomPersonne, Spectacle spectacle) {
        super(nomPersonne, spectacle);
    }

    @Override
    public double calculerPrix() {
        return spectacle.getPrixBillet() * (1 - REDUCTION);
    }

    @Override
    public String toString() {
        return super.toString() + " (Tarif étudiant -20%)";
    }
}

// Réservation chômeur (30% de réduction)
class ReservationChomeur extends Reservation {
    private static final double REDUCTION = 0.30;

    public ReservationChomeur(String nomPersonne, Spectacle spectacle) {
        super(nomPersonne, spectacle);
    }

    @Override
    public double calculerPrix() {
        return spectacle.getPrixBillet() * (1 - REDUCTION);
    }

    @Override
    public String toString() {
        return super.toString() + " (Tarif chômeur -30%)";
    }
}

// Réservation VIP (+50€ supplément)
class ReservationVIP extends Reservation {
    private static final double SUPPLEMENT = 50.0;

    public ReservationVIP(String nomPersonne, Spectacle spectacle) {
        super(nomPersonne, spectacle);
    }

    @Override
    public double calculerPrix() {
        return spectacle.getPrixBillet() + SUPPLEMENT;
    }

    @Override
    public String toString() {
        return super.toString() + " (Pass VIP +50€)";
    }
}

// Classe principale pour tester
public class exercice4 {
    public static void main(String[] args) {
        // Création des spectacles
        Spectacle concert = new Spectacle("Concert de Jazz", 80.0);
        Spectacle theatre = new Spectacle("Roméo et Juliette", 45.0);

        System.out.println("Système de Réservation de Spectacles\n");

        // Création des réservations avec différentes formules
        Reservation[] reservations = {
            new ReservationStandard("Jean Dupont", concert),
            new ReservationEtudiant("Marie Martin", concert),
            new ReservationChomeur("Pierre Bernard", theatre),
            new ReservationVIP("Sophie Dubois", concert),
            new ReservationEtudiant("Lucas Petit", theatre),
            new ReservationVIP("Emma Richard", theatre)
        };

        // Affichage de toutes les réservations avec leurs prix
        System.out.println("Liste des réservations");
        for (Reservation r : reservations) {
            System.out.println(r);
        }

        // Affichage du total des revenus
        double total = 0;
        for (Reservation r : reservations) {
            total += r.calculerPrix();
        }
        System.out.println("\nTotal des revenus: " + total + "€");
    }
}
