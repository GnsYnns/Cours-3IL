public class MainChien {
    public static void main(String[] args) {
        Chien malou = new Chien("Malou", 10);
        try {
            malou.aboyer(-2);
        } catch (ChienException e) {
            System.out.println(e.getMessage());
        }

        malou.amuser();

        try {
            malou.aboyerAvecSaisie();
        } catch (ChienException e) {
            System.out.println(e.getMessage());
        }
    }
}
