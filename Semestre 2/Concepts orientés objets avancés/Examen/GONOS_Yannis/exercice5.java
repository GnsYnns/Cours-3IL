public abstract class Notification{
    protected String destinataire;
    public abstract void envoyer();

}

public class NotificationEmail extends Notification{
    public void envoyer(){
        // envoi par e-mail
    }
}

public class NotificationSMS extends Notification{
    public void envoyer(){
        // envoi par SMS
    }
}

public class NotificationPush extends Notification{
    public void envoyer(){
        // envoi par push
    }
}