package fr.il3.films.bo;

import java.util.Objects;

public class Film {
    private Integer id;
    private String titre;
    private int duree;
    private int annee;
    private String realisateur;

    public Film(Integer id, String titre, int duree, int annee, String realisateur) {
        this.id = id;
        this.titre = titre;
        this.duree = duree;
        this.annee = annee;
        this.realisateur = realisateur;
    }

    public Film(String titre, int duree, int annee, String realisateur) {
        this(null, titre, duree, annee, realisateur);
    }

    public Integer getId() { return id; }
    public void setId(Integer id) { this.id = id; }
    public String getTitre() { return titre; }
    public void setTitre(String titre) { this.titre = titre; }
    public int getDuree() { return duree; }
    public void setDuree(int duree) { this.duree = duree; }
    public int getAnnee() { return annee; }
    public void setAnnee(int annee) { this.annee = annee; }
    public String getRealisateur() { return realisateur; }
    public void setRealisateur(String realisateur) { this.realisateur = realisateur; }

    @Override
    public boolean equals(Object objet) {
        return objet instanceof Film film && Objects.equals(id, film.id);
    }

    @Override
    public int hashCode() { return Objects.hashCode(id); }
}
