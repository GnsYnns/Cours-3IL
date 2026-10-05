package fr.il3.pendu.bo;

public class Word {
    private final String value;
    private final boolean userAdded;

    public Word(String value, boolean userAdded) {
        this.value = value;
        this.userAdded = userAdded;
    }

    public String getValue() { return value; }
    public boolean isUserAdded() { return userAdded; }

    @Override
    public String toString() { return value; }
}
