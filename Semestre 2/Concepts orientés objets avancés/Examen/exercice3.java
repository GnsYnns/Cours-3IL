// Interface commune pour tous les moyens de paiement
interface MoyenPaiement {
    void payer(double montant);
}

// Carte bleue
class CarteBleue implements MoyenPaiement {
    @Override
    public void payer(double montant) {
        // Code de paiement par carte bleue
    }
}

// PayPal
class PayPal implements MoyenPaiement {
    @Override
    public void payer(double montant) {
        // Code de paiement via PayPal
    }
}

// Chèque cadeau
class ChequeCadeau implements MoyenPaiement {
    @Override
    public void payer(double montant) {
        // Code de paiement par chèque cadeau
    }
}

// Exemple d'utilisation polymorphe
class ApplicationPaiement {
    public void effectuerPaiement(MoyenPaiement moyen, double montant) {
        moyen.payer(montant);  // Appel polymorphique
    }
}