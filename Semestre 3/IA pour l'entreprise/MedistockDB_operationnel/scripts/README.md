# MedistockDB – Migration et nettoyage opérationnels

Ce dossier contient la chaine de traitement qui transforme les fichiers CSV bruts de `MedistockDB` en une base SQLite propre, prête à être exploitée pour le projet IA.

## Structure

```
MedistockDB_operationnel/
├── scripts/
│   ├── README.md            # ce fichier
│   ├── config.py            # chemins et paramètres
│   └── migrate.py           # script principal de migration + nettoyage
└── medistock_op.db          # base SQLite générée (créée à l'exécution)
```

## Prérequis

- Python 3 (aucune librairie externe requise : utilise uniquement `csv`, `sqlite3`, `datetime`, `os`, `statistics`, `collections`, `re`).
- Les fichiers sources doivent être présents dans `MedistockDB/` au même niveau que `MedistockDB_operationnel/`.

## Exécution

```bash
python3 scripts/migrate.py
```

Le script produit :

- `../medistock_op.db` : base SQLite nettoyée.
- `../migration_report.txt` : rapport qualité et compte-rendu des opérations.

## Tables créées

### Tables sources (préservées telles quelles)

- `src_produits`
- `src_fournisseurs`
- `src_etablissements`
- `src_commandes_clients`
- `src_lignes_commande`
- `src_stocks`
- `src_ruptures`
- `src_produits_perimes`

### Tables nettoyées / opérationnelles

- `produits` : référentiel produits avec drapeaux qualité.
- `etablissements` : clients simplifiés.
- `fournisseurs` : fournisseurs avec délai/taux de service numériques.
- `commandes` : commandes dédupliquées et validées.
- `lignes_commande` : lignes filtrées sur les commandes valides.
- `stocks` : stocks avec drapeaux d'anomalie.
- `ruptures` : ruptures avec durée calculée.
- `peremptions` : produits périmés avec drapeaux outliers et valeur recalculée.

### Tables de synthèse

- `qualite_journal` : log de toutes les anomalies détectées (id, table, champ, id_ligne, message).
- `indicateurs_synthese` : indicateurs clés calculés sur la base nettoyée.

## Règles de nettoyage appliquées

| Problème source | Traitement |
|---|---|
| Commande dupliquée avec contradictions (`CMD000002`) | Conserve la ligne canonique (première occurrence), signale l'anomalie. |
| Montant ou prix manquant | Valeur mise à NULL ; anomalie journalisée. |
| Prix de vente inférieur au prix d'achat | Drapeau `anomalie_marge = 1` ; valeur conservée pour validation métier. |
| Libellé produit vide | Drapeau `anomalie_libelle = 1`. |
| Stock négatif | Drapeau `anomalie_stock_negatif = 1` ; quantité conservée telle quelle (à expertiser). |
| Stock sous seuil de sécurité | Drapeau `alerte_sous_securite = 1`. |
| Péremption avec quantité extrême (> 10 000) | Drapeau `anomalie_quantite_extreme = 1` ; valeur recalculée depuis prix d'achat. |
| Péremption avec valeur ou quantité manquante | Reconstitution par `prix_achat * quantite` si possible ; anomalie sinon. |
| Rupture avec date de fin antérieure au début | Date corrigée si possible, sinon ligne rejetée. |

## Utilisation de la base SQLite

```bash
sqlite3 medistock_op.db
.mode column
.headers on
SELECT * FROM indicateurs_synthese;
```

## Vérifications proposées

Le rapport final affiche :

- volumétrie source vs opérationnelle ;
- nombre d'anomalies par table et par type ;
- indicateurs métiers : montant des commandes, stocks, ruptures, péremptions ;
- cohérence des clés étrangères après migration.
