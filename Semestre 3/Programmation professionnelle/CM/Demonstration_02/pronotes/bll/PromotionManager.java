package demo02.fr.il3.pronotes.bll;

import demo02.fr.il3.pronotes.bo.Promotion;
import demo02.fr.il3.pronotes.bo.Stagiaire;
import demo02.fr.il3.pronotes.dal.DAOFactory;
import demo02.fr.il3.pronotes.dal.PromoDAO;
import demo02.fr.il3.pronotes.dal.PromoDAOFichiers;
import demo02.fr.il3.pronotes.dal.PromoDAOJdbc;
import demo02.fr.il3.pronotes.exceptions.PromotionException;

public class PromotionManager {
    private static PromotionManager instance;

    private PromotionManager(){

    }

    public static PromotionManager getInstance(){
        if(instance==null){
            instance = new PromotionManager();
        }
        return  instance;
    }

    public void creerPromotion(Promotion p){
        //PromoDAOFichiers promoDAO = new PromoDAOFichiers();
        PromoDAO promoDAO = DAOFactory.getPromoDAO();
        promoDAO.enregistrerNouvellePromotion(p);
    }

    public void ajouterStagiaire(Promotion p, Stagiaire s) throws PromotionException{
        if(p.getNbStagiaires()>25){
            throw new PromotionException("La promotion est déjà remplie !");
        }


        //Si tout s'est bien passé
        p.ajouterStagiaire(s);
    }
}
