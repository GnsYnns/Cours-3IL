/**
 * 
 */
import java.util.GregorianCalendar;
import java.util.Scanner;

/**
 * @author bmartin
 *
 */
public class ModuleTest_exercice3 {

	/**
	 * @param args
	 */
	public static void main(String[] args) {
		//A vous de constituer votre module de test afin d'obtenir le résultats attendus
		
		//creation de 2,3 auteurs
		Auteur brunoMars = new Auteur("Mars", "Bruno", "www.brunomars.com/fr");
		Auteur slash = new Auteur("Slash", "Slash", "https://twitter.com/slash", null);
		Auteur gillesLegardinier = new Auteur("Legardinier", "Gilles", null);
		
		
		System.out.println("** Les auteurs");
		System.out.println("**************");
		System.out.println(brunoMars);
		System.out.println(slash);
		System.out.println(gillesLegardinier);
		
		
		//creation de 2,3 editeurs
		Editeur pocket = new Editeur("Pocket", "12 avenue d'Italie - 75013 Paris", "www.pocket.fr");
		
		
		System.out.println("** Les editeurs");
		System.out.println("***************");
		System.out.println(pocket);
		
		
		//creation de 2,3 livres
		Livre completementCrame = new Livre("Complètement cramé", new GregorianCalendar(2014, 2, 13).getTime(),
				7.60f, gillesLegardinier, pocket);
		Livre demainJArrete = new Livre("Demain j'arrête !", new GregorianCalendar(2011, 10, 10).getTime(),
				6.52f, gillesLegardinier, pocket);
		
		
		System.out.println("** Les livres");
		System.out.println("*************");
		System.out.println(completementCrame);
		System.out.println(demainJArrete);
		
		
		//creation de 2,3 cd
		Cd unorthodoxJukebox = new Cd("Unorthodox Jukebox", new GregorianCalendar(2012, 11, 5).getTime(),
				10.30f, brunoMars);
		Cd slashBySlash = new Cd("Slash by Slash", new GregorianCalendar(2010, 3, 5).getTime(),
				11.52f, slash);
		
		System.out.println("** Les cd");
		System.out.println("*********");
		System.out.println(unorthodoxJukebox);
		System.out.println(slashBySlash);
		
		
		//ajouter les produits au catalogue
		Catalogue catalogue = new Catalogue();
		catalogue.add(completementCrame);
		catalogue.add(demainJArrete);
		catalogue.add(unorthodoxJukebox);
		catalogue.add(slashBySlash);
		
		
		//tester le polymorphisme (en affichant un livre issu du catalogue avec son prix de vente)
		System.out.println("** polymorphisme");
		System.out.println("****************");
		Produit produit = catalogue.get(1);
		System.out.println(produit);
		
		
		//ajouter une piste à un cd issu du catalogue
		Cd cd = (Cd) catalogue.get(2);
		cd.addPiste(1, "Gorilla", 244);
		System.out.println(cd);
		
		
		//lister l'intégralité du catalogue
		System.out.println("** Le catalogue complet");
		System.out.println("***********************");
		afficher(catalogue.extract());
		
		
		//extraire les produits par type du catalogue
		System.out.println("** Les livres au catalogue");
		System.out.println("**************************");
		afficher(catalogue.extract(completementCrame));
		
		
		//extraire les produits par type du catalogue
		System.out.println("** Les cds au catalogue");
		System.out.println("***********************");
		afficher(catalogue.extract(unorthodoxJukebox));
		

		
		System.out.println("Appuyez sur entrée pour sortir du test...");
		Scanner sc = new Scanner(System.in);
		sc.nextLine();
		sc.close();
		
	}

	private static void afficher(Produit[] produits) {
		for (Produit produit : produits) {
			System.out.println(produit);
		}
	}

}
