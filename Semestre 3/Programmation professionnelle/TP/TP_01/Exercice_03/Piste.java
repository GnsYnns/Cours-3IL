import java.util.Date;

public class Piste {
    private int numero;
    private String intitule;
    private Date duree;

    public Piste(int numero, String intitule, int duree) {
        this.numero = numero;
        this.intitule = intitule;
        this.duree = new Date(duree * 1000L);
    }

    @Override
    public String toString() {
        long secondes = duree.getTime() / 1000;
        return "Piste [numero=" + numero + ", intitule=" + intitule + ", duree="
                + secondes / 60 + " min " + secondes % 60 + " s]";
    }
}
