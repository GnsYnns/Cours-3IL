#include <vector>
#include <string>

// Figure 2 : Définition de l'énumération des couleurs
enum Coul { v, o, r };

class Tunnel; // Pré-déclaration pour la navigabilité

class Vehicule {
public:
    // Méthodes issues de la Figure 2
    void rouler();
    void sortie(); // Appelle Tunnel::sortie() selon Fig 3

    // Navigabilité vers le tunnel où il est engagé ou attend
    Tunnel* tunnel_actuel;
};

class Feu {
public:
    Coul couleur;
    // Méthode de la Figure 2, paramétrée selon la Fig 3
    void changer_coul(Coul nouvelle_couleur);
};

class Tunnel {
private:
    // Attributs Fig 2
    int etat; 
    int sens_courant; // /sens_courant (dérivé)

public:
    // Figure 1 & 2 : Composition de 2 feux (Est et Ouest)
    Feu feux[2];

    // Figure 2 : Associations avec contrainte {séquence}
    // Utilisation de std::vector pour garantir l'ordre (FIFO)
    std::vector<Vehicule*> attente_eo;
    std::vector<Vehicule*> attente_oe;
    
    // Figure 4 : Le tunnel peut contenir plusieurs véhicules (0..*)
    std::vector<Vehicule*> engages;

    // Méthodes Fig 2
    int nb_voit_eng();
    bool est_libre();
    bool est_occupe();
    
    // Méthodes issues des interactions Fig 3 et transitions Fig 4
    void demande(Vehicule* v, std::string sens);
    void autoriser(Vehicule* v);
    void sortie(Vehicule* v);
};