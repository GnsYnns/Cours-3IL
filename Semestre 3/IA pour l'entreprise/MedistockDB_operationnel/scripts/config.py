#!/usr/bin/env python3
"""Configuration de la migration MedistockDB -> SQLite."""

import os

BASE_DIR = os.path.abspath(os.path.join(os.path.dirname(__file__), ".."))
SRC_DIR = os.path.abspath(
    os.path.join(BASE_DIR, "..", "MedistockDB")
)
DB_PATH = os.path.join(BASE_DIR, "medistock_op.db")
REPORT_PATH = os.path.join(BASE_DIR, "migration_report.txt")

CSV_FILES = {
    "src_produits": "medistock_produits.csv",
    "src_fournisseurs": "medistock_fournisseurs.csv",
    "src_etablissements": "medistock_etablissements.csv",
    "src_commandes_clients": "medistock_commandes_clients.csv",
    "src_lignes_commande": "medistock_lignes_commande.csv",
    "src_stocks": "medistock_stocks.csv",
    "src_ruptures": "medistock_ruptures.csv",
    "src_produits_perimes": "medistock_produits_perimes.csv",
}

SEPARATOR = ";"
ENCODING = "utf-8-sig"

# Seuils de nettoyage
QTE_PEREMPTION_MAX = 10_000
