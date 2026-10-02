CREATE TABLE produits (
	id_produit VARCHAR(10) PRIMARY KEY NOT NULL,
	libelle VARCHAR(200) NOT NULL,
	categorie VARCHAR(100) NOT NULL,
	fabricant VARCHAR(100) NOT NULL,
	prix_achat NUMERIC(10,2) NOT NULL CHECK (prix_achat >= 0),
	prix_vente NUMERIC(10,2) NOT NULL CHECK (prix_vente >= prix_achat),
	duree_conservation_jours INT NOT NULL CHECK (duree_conservation_jours >= 0),
	criticite INT NOT NULL CHECK (criticite BETWEEN 1 AND 5)
);

CREATE TABLE fournisseurs (
	id_fournisseur VARCHAR(10) PRIMARY KEY NOT NULL,
	nom VARCHAR(150) NOT NULL,
	pays VARCHAR(100) NOT NULL,
	delai_livraison_jours INT NOT NULL CHECK (delai_livraison_jours >= 0),
	taux_service NUMERIC(5,2) NOT NULL CHECK (taux_service BETWEEN 0 AND 100)
);

CREATE TABLE etablissements (
	id_etablissement VARCHAR(10) PRIMARY KEY NOT NULL,
	nom VARCHAR(150) NOT NULL,
	type_etablissement VARCHAR(50) NOT NULL,
	ville VARCHAR(100) NOT NULL,
	region VARCHAR(100) NOT NULL,
	nb_lits INT CHECK (nb_lits >= 0)
);

CREATE TABLE entrepots (
	id_entrepot VARCHAR(10) PRIMARY KEY NOT NULL,
	nom VARCHAR(100) NOT NULL,
	ville VARCHAR(100) NOT NULL,
	capacite_max INT
);

CREATE TABLE commandes (
	id_commande VARCHAR(10) PRIMARY KEY NOT NULL,
	id_etablissement VARCHAR(10) NOT NULL,
	date_commande DATE NOT NULL,
	montant_total NUMERIC(12,2) NOT NULL CHECK (montant_total >= 0),
	urgence BOOLEAN NOT NULL,
	CONSTRAINT fk_commandes_etablissement
	FOREIGN KEY (id_etablissement)
	REFERENCES etablissements(id_etablissement)
);

CREATE TABLE lignes_commande (
	id_ligne VARCHAR(10) PRIMARY KEY NOT NULL,
	id_commande VARCHAR(10) NOT NULL,
	id_produit VARCHAR(10) NOT NULL,
	quantite INT NOT NULL CHECK (quantite > 0),
	 
	CONSTRAINT fk_ligne_commande
	FOREIGN KEY (id_commande)
	REFERENCES commandes(id_commande),
	 
	CONSTRAINT fk_ligne_produit
	FOREIGN KEY (id_produit)
	REFERENCES produits(id_produit)
);

CREATE TABLE stocks_entrepots(CREATE TABLE stocks (
	id_stock VARCHAR(10) PRIMARY KEY NOT NULL,
	id_entrepot VARCHAR(10) NOT NULL,
	id_produit VARCHAR(10) NOT NULL,
	date_stock DATE NOT NULL,
	stock_disponible INT NOT NULL CHECK (stock_disponible >= 0),
	stock_securite INT NOT NULL CHECK (stock_securite >= 0),
	 
	CONSTRAINT fk_stock_entrepot
	FOREIGN KEY (id_entrepot)
	REFERENCES entrepots(id_entrepot),
	 
	CONSTRAINT fk_stock_produit
	FOREIGN KEY (id_produit)
	REFERENCES produits(id_produit)
);

CREATE TABLE fournisseurs (
	id_fournisseur VARCHAR(6) PRIMARY KEY NOT NULL,
	nom_fournisseur VARCHAR(100),
	pays VARCHAR(50),
	ville VARCHAR(50),
	delai_livraison_jours INT,
	taux_service NUMERIC
);

CREATE TABLE ruptures_stock (
    id_rupture VARCHAR(10) PRIMARY KEY NOT NULL,
    id_produit VARCHAR(10) NOT NULL,
    id_entrepot VARCHAR(10) NOT NULL,
    date_debut DATE NOT NULL,
    date_fin DATE,
    impact_estime_eur NUMERIC(12,2) NOT NULL CHECK (impact_estime_eur >= 0),

    CONSTRAINT fk_rupture_produit
        FOREIGN KEY (id_produit)
        REFERENCES produits(id_produit),

    CONSTRAINT fk_rupture_entrepot
        FOREIGN KEY (id_entrepot)
        REFERENCES entrepots(id_entrepot),

    CONSTRAINT chk_dates_rupture
        CHECK (date_fin IS NULL OR date_fin >= date_debut)
);

CREATE TABLE produits_perimes (
	id_peremption VARCHAR(10) PRIMARY KEY NOT NULL,
	id_produit VARCHAR(10) NOT NULL,
	id_entrepot VARCHAR(10) NOT NULL,
	date_peremption DATE NOT NULL,
	quantite_perimee INT NOT NULL CHECK (quantite_perimee > 0),
	valeur_perdue_eur NUMERIC(12,2) NOT NULL CHECK (valeur_perdue_eur >= 0),
	 
	CONSTRAINT fk_perime_produit
	FOREIGN KEY (id_produit)
	REFERENCES produits(id_produit),
	 
	CONSTRAINT fk_perime_entrepot
	FOREIGN KEY (id_entrepot)
	REFERENCES entrepots(id_entrepot)
);