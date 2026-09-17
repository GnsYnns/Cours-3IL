import java.util.Arrays;

public class Catalogue {
    private int indexCatalogue;
    private final Produit[] produits = new Produit[50];

    public Produit[] extract() {
        return Arrays.copyOf(produits, indexCatalogue);
    }

    public Produit[] extract(Produit simple) {
        Produit[] selection = new Produit[indexCatalogue];
        int taille = 0;
        for (int i = 0; i < indexCatalogue; i++) {
            if (produits[i].getClass().equals(simple.getClass())) {
                selection[taille] = produits[i];
                taille++;
            }
        }
        return Arrays.copyOf(selection, taille);
    }

    public void add(Produit produit) {
        produits[indexCatalogue] = produit;
        indexCatalogue++;
    }

    public Produit get(int index) {
        return produits[index];
    }
}
