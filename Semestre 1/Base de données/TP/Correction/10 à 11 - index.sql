USE Location;

-- 10.	L’ajout d’index pour accélérer les jointures
CREATE INDEX in_fiches_noCli ON Fiches(noCli);
CREATE INDEX in_lignesFic_refart ON LignesFic(refart);
CREATE INDEX in_articles_noModele ON Articles(noModele);
CREATE INDEX in_modeles_codes ON Modeles(codeGam, codeCate);
CREATE INDEX in_grilleTarifs_codeCate ON GrilleTarifs(codeCate);

-- 11.	L’ajout d’index pour accélérer les recherches et les tris
CREATE INDEX in_clients_nomPre ON clients(nom, prenom) INCLUDE(ville);
