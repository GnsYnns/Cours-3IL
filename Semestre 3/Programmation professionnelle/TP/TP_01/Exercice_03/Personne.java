public abstract class Personne {
    protected String siteWeb;

    protected Personne(String siteWeb) {
        this.siteWeb = siteWeb;
    }

    @Override
    public String toString() {
        return siteWeb == null ? "Personne []" : "Personne [siteWeb=" + siteWeb + "]";
    }
}
