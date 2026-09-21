package demo02.fr.il3.pronotes.bll;

public class StagiaireManager {
    private static StagiaireManager manager;

    private StagiaireManager(){

    }

    public static StagiaireManager getStagiaireManager(){
        if(manager==null){
            manager = new StagiaireManager();
        }
        return manager;
    }

    public void ajouterStagiaire(){

    }
}
