public class Operation {

    public static int ajouter(int a, int b) throws DepassementCapaciteException {
        try {
            return Math.addExact(a, b);
        } catch (ArithmeticException exception) {
            throw new DepassementCapaciteException();
        }
    }

    public static int soustraire(int a, int b) throws DepassementCapaciteException {
        try {
            return Math.subtractExact(a, b);
        } catch (ArithmeticException exception) {
            throw new DepassementCapaciteException();
        }
    }

    public static int multiplier(int a, int b) throws DepassementCapaciteException {
        try {
            return Math.multiplyExact(a, b);
        } catch (ArithmeticException exception) {
            throw new DepassementCapaciteException();
        }
    }
}
