import java.util.InputMismatchException;
import java.util.Scanner;

public class Demo {
    public static void main(String[] args) {
        Scanner scan = new Scanner(System.in);
        boolean saisieOK = false;

        while(!saisieOK){
            System.out.println("Entrez un nombre :");
            try{
                int nb = scan.nextInt();
                saisieOK = true; //Exécuté uniquement si tout va bien sur la ligne d'avant
            }catch(InputMismatchException e){
                System.out.println("Entrez un nombre à l'aide de chiffres uniquement");
                scan.nextLine();
            }
        }

    }
}
