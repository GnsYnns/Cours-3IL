import pandas as pd
import sys

def moteur_comptable(fichier_exercice, fichier_referentiel):
    try:
        ref = pd.read_csv(fichier_referentiel)
        exo = pd.read_csv(fichier_exercice)
        
        def trouver_categorie(poste):
            poste_low = str(poste).lower()
            for _, row in ref.iterrows():
                if row['Mot_Cle'] in poste_low:
                    return row['Categorie'], row['Sous_Categorie']
            return "A classer", "A classer"

        # Classification automatique
        exo[['Categorie', 'Sous_Categorie']] = exo.apply(
            lambda r: pd.Series(trouver_categorie(r['Poste'])), axis=1
        )
        
        # Calculs des masses [cite: 6, 31, 32]
        total_actif = exo[exo['Categorie'] == 'Actif']['Montant'].sum()
        total_passif = exo[exo['Categorie'] == 'Passif']['Montant'].sum()
        difference = total_actif - total_passif
        
        # --- PRÉPARATION DES LIGNES DE CALCUL POUR L'EXPORT ---
        lignes_synthese = pd.DataFrame([
            {"Poste": "", "Montant": None, "Categorie": "", "Sous_Categorie": ""}, # Ligne vide pour la clarté
            {"Poste": ">>> TOTAL ACTIF", "Montant": total_actif, "Categorie": "SYNTHESE", "Sous_Categorie": ""},
            {"Poste": ">>> TOTAL PASSIF (Hors équilibre)", "Montant": total_passif, "Categorie": "SYNTHESE", "Sous_Categorie": ""},
            {"Poste": ">>> DIFFERENCE (Capital ou Résultat)", "Montant": abs(difference), "Categorie": "EQUILIBRE", "Sous_Categorie": ""}
        ])
        
        # Fusion du tableau de base et des calculs
        df_final = pd.concat([exo, lignes_synthese], ignore_index=True)
        
        # Affichage console pour contrôle immédiat
        print("\n" + "="*50)
        print("             BILAN COMPTABLE GÉNÉRÉ")
        print("="*50)
        print(df_final.to_string(index=False))
        print("="*50)
        
        # --- EXPORTS ---
        df_final.to_excel("resultat_bilan.xlsx", index=False)
        df_final.to_csv("resultat_bilan.csv", index=False)
        
        print(f"\n✅ Fichiers générés avec les calculs d'équilibre !")

    except Exception as e:
        print(f"❌ Erreur : {e}")

if __name__ == "__main__":
    if len(sys.argv) < 3:
        print("Usage: python3 compta.py exercice.csv referentiel.csv")
    else:
        moteur_comptable(sys.argv[1], sys.argv[2])