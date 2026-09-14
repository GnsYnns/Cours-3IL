public class DoubleValueException extends Exception {
    public DoubleValueException(Integer value) {
        super("La valeur " + value + " est déjà présente dans le tableau.");
    }
}
