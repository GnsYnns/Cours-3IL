public class EmptyValueException extends RuntimeException {
    public EmptyValueException(int index) {
        super("La case d'index " + index + " ne contient aucune valeur.");
    }
}
