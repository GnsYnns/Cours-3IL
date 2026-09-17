import java.util.Scanner;

public class Chien {
    String nom;
    int age;

    public Chien(String nom, int age){
        this.nom = nom;
        this.age=age;
    }

    public void aboyer(int nbFois) throws ChienException{
        if(nbFois>0){
            for(int i=0;i<nbFois;i++){
                System.out.println("Wouf");
            }
        }else{
            throw new ChienException("Le nombre d'aboiement doit être positif !");
        }
    }

    public void amuser(){
        System.out.println("Je rattrape la balle");
        try {
            this.aboyer(2);
        } catch (ChienException e) {
            System.out.println(e.getMessage());
        }
    }

    public void aboyerAvecSaisie() throws ChienException{
        Scanner scan = new Scanner(System.in);
        System.out.println("Saisir le nombre d'aboiement :");
        int nbWouf = scan.nextInt();
        this.aboyer(nbWouf);
    }
}
