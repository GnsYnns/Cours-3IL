import java.util.Objects;

public class Tableau {
    private int idxLibre;
    private final Integer[] valeurs;

    public Tableau(int taille) {
        valeurs = new Integer[taille];
    }

    public void add(Integer value) throws DoubleValueException {
        if (find(value)) {
            throw new DoubleValueException(value);
        }

        valeurs[idxLibre] = value;
        idxLibre++;
    }

    public Integer get(int index) {
        Integer value = valeurs[index];
        if (value == null) {
            throw new EmptyValueException(index);
        }
        return value;
    }

    public boolean find(Integer value) {
        for (int i = 0; i < idxLibre; i++) {
            if (Objects.equals(valeurs[i], value)) {
                return true;
            }
        }
        return false;
    }
}
