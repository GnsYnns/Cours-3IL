package demo02.fr.il3.pronotes.dal;

public class DAOFactory {
    public static PromoDAO getPromoDAO(){
        PromoDAO promoDAO = new PromoDAOFichiers();
        return promoDAO;
    }
}
