#!/usr/bin/env python3
"""Migration et nettoyage de MedistockDB vers une base SQLite opérationnelle.

Aucune dépendance externe requise : utilise uniquement la bibliothèque standard.
"""

import csv
import os
import re
import sqlite3
import statistics
from collections import defaultdict
from datetime import datetime

from config import BASE_DIR, CSV_FILES, DB_PATH, ENCODING, REPORT_PATH, SEPARATOR, SRC_DIR, QTE_PEREMPTION_MAX


# ---------------------------------------------------------------------------
# Utilitaires
# ---------------------------------------------------------------------------

def clean_float(v):
    if v is None:
        return None
    if isinstance(v, (int, float)):
        return float(v)
    try:
        return float(str(v).strip().replace(" ", "").replace(",", "."))
    except (ValueError, AttributeError):
        return None


def parse_date(v, fr_format=False):
    """Parse une date au format jj/mm/aaaa ou aaaa-mm-jj."""
    if not v or not str(v).strip():
        return None
    try:
        if fr_format:
            return datetime.strptime(v.strip(), "%d/%m/%Y").date()
        return datetime.strptime(v.strip(), "%Y-%m-%d").date()
    except ValueError:
        return None


def read_csv(filename):
    path = os.path.join(SRC_DIR, filename)
    with open(path, encoding=ENCODING, newline="") as f:
        reader = csv.DictReader(f, delimiter=SEPARATOR)
        return list(reader), reader.fieldnames


def normalize_id(s):
    if s is None:
        return None
    return str(s).strip()


# ---------------------------------------------------------------------------
# Journal qualité
# ---------------------------------------------------------------------------

class QualiteJournal:
    def __init__(self):
        self.rows = []

    def add(self, table, champ, ligne_id, message):
        self.rows.append((table, champ or "", ligne_id or "", message))

    def comptage(self):
        by_table = defaultdict(int)
        by_type = defaultdict(int)
        for table, champ, _lid, msg in self.rows:
            by_table[table] += 1
            # Le message est supposé commencer par un code court, ex: [DOUBLON]
            m = re.match(r"\[([A-Z_]+)\]", msg)
            key = m.group(1) if m else "AUTRE"
            by_type[key] += 1
        return dict(by_table), dict(by_type)


JOURNAL = QualiteJournal()


# ---------------------------------------------------------------------------
# Schéma opérationnel
# ---------------------------------------------------------------------------

DDL = """
-- Tables sources (copie brute)
CREATE TABLE IF NOT EXISTS src_produits (
    id_produit TEXT PRIMARY KEY,
    libelle TEXT,
    categorie TEXT,
    fabricant TEXT,
    prix_achat REAL,
    prix_vente REAL,
    duree_conservation_jours INTEGER,
    criticite TEXT
);

CREATE TABLE IF NOT EXISTS src_fournisseurs (
    id_fournisseur TEXT PRIMARY KEY,
    nom TEXT,
    pays TEXT,
    delai_livraison_jours INTEGER,
    taux_service REAL
);

CREATE TABLE IF NOT EXISTS src_etablissements (
    id_etablissement TEXT PRIMARY KEY,
    nom TEXT,
    type_etablissement TEXT,
    region TEXT,
    nb_lits INTEGER
);

CREATE TABLE IF NOT EXISTS src_commandes_clients (
    id_commande TEXT,
    id_etablissement TEXT,
    date_commande TEXT,
    montant_total REAL,
    urgence TEXT
);

CREATE TABLE IF NOT EXISTS src_lignes_commande (
    id_ligne TEXT PRIMARY KEY,
    id_commande TEXT,
    id_produit TEXT,
    quantite INTEGER
);

CREATE TABLE IF NOT EXISTS src_stocks (
    id_stock TEXT PRIMARY KEY,
    id_entrepot TEXT,
    id_produit TEXT,
    date_stock TEXT,
    stock_disponible INTEGER,
    stock_securite INTEGER
);

CREATE TABLE IF NOT EXISTS src_ruptures (
    id_rupture TEXT PRIMARY KEY,
    id_produit TEXT,
    id_entrepot TEXT,
    date_debut TEXT,
    date_fin TEXT,
    impact_estime_eur REAL
);

CREATE TABLE IF NOT EXISTS src_produits_perimes (
    id_peremption TEXT PRIMARY KEY,
    id_produit TEXT,
    date_peremption TEXT,
    valeur_detruite_eur REAL,
    quantite INTEGER
);

-- Tables nettoyées / opérationnelles
CREATE TABLE IF NOT EXISTS produits (
    id_produit TEXT PRIMARY KEY,
    libelle TEXT,
    categorie TEXT,
    fabricant TEXT,
    prix_achat REAL,
    prix_vente REAL,
    duree_conservation_jours INTEGER,
    criticite TEXT,
    marge_pcent REAL,
    anomalie_libelle INTEGER,
    anomalie_prix_achat_manquant INTEGER,
    anomalie_prix_vente_manquant INTEGER,
    anomalie_marge_negative INTEGER
);

CREATE TABLE IF NOT EXISTS fournisseurs (
    id_fournisseur TEXT PRIMARY KEY,
    nom TEXT,
    pays TEXT,
    delai_livraison_jours INTEGER,
    taux_service REAL
);

CREATE TABLE IF NOT EXISTS etablissements (
    id_etablissement TEXT PRIMARY KEY,
    nom TEXT,
    type_etablissement TEXT,
    region TEXT,
    nb_lits INTEGER
);

CREATE TABLE IF NOT EXISTS commandes (
    id_commande TEXT PRIMARY KEY,
    id_etablissement TEXT,
    date_commande TEXT,
    date_commande_iso TEXT,
    montant_total REAL,
    urgence INTEGER,
    anomalie_montant_manquant INTEGER,
    anomalie_doublon_contradictoire INTEGER
);

CREATE TABLE IF NOT EXISTS lignes_commande (
    id_ligne TEXT PRIMARY KEY,
    id_commande TEXT,
    id_produit TEXT,
    quantite INTEGER,
    FOREIGN KEY (id_commande) REFERENCES commandes(id_commande),
    FOREIGN KEY (id_produit) REFERENCES produits(id_produit)
);

CREATE TABLE IF NOT EXISTS stocks (
    id_stock TEXT PRIMARY KEY,
    id_entrepot TEXT,
    id_produit TEXT,
    date_stock TEXT,
    date_stock_iso TEXT,
    stock_disponible INTEGER,
    stock_securite INTEGER,
    anomalie_stock_negatif INTEGER,
    alerte_sous_securite INTEGER
);

CREATE TABLE IF NOT EXISTS ruptures (
    id_rupture TEXT PRIMARY KEY,
    id_produit TEXT,
    id_entrepot TEXT,
    date_debut TEXT,
    date_debut_iso TEXT,
    date_fin TEXT,
    date_fin_iso TEXT,
    duree_jours INTEGER,
    impact_estime_eur REAL,
    anomalie_date_fin_avant_debut INTEGER
);

CREATE TABLE IF NOT EXISTS peremptions (
    id_peremption TEXT PRIMARY KEY,
    id_produit TEXT,
    date_peremption TEXT,
    date_peremption_iso TEXT,
    valeur_detruite_eur REAL,
    quantite INTEGER,
    valeur_calculee_eur REAL,
    anomalie_quantite_extreme INTEGER,
    anomalie_valeur_manquante INTEGER,
    anomalie_quantite_manquante INTEGER
);

-- Journal qualité
CREATE TABLE IF NOT EXISTS qualite_journal (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    table_concernee TEXT,
    champ TEXT,
    id_ligne TEXT,
    message TEXT,
    horodatage TEXT DEFAULT CURRENT_TIMESTAMP
);

-- Synthèse d'indicateurs
CREATE TABLE IF NOT EXISTS indicateurs_synthese (
    indicateur TEXT PRIMARY KEY,
    valeur REAL,
    unite TEXT,
    commentaire TEXT
);
"""


# ---------------------------------------------------------------------------
# Chargement des sources
# ---------------------------------------------------------------------------

def load_sources(conn):
    for table, filename in CSV_FILES.items():
        rows, headers = read_csv(filename)
        placeholders = ", ".join(["?"] * len(headers))
        cols = ", ".join(headers)
        conn.execute(f"DELETE FROM {table}")
        conn.executemany(
            f"INSERT INTO {table} ({cols}) VALUES ({placeholders})",
            [tuple(r[h] for h in headers) for r in rows],
        )
    conn.commit()


# ---------------------------------------------------------------------------
# Nettoyage
# ---------------------------------------------------------------------------

def migrate_produits(conn):
    rows = conn.execute("SELECT * FROM src_produits").fetchall()
    out = []
    for r in rows:
        id_produit = normalize_id(r["id_produit"])
        libelle = (r["libelle"] or "").strip()
        cat = (r["categorie"] or "").strip() or None
        fabricant = (r["fabricant"] or "").strip() or None
        prix_achat = clean_float(r["prix_achat"])
        prix_vente = clean_float(r["prix_vente"])
        duree = int(r["duree_conservation_jours"]) if str(r["duree_conservation_jours"]).strip().isdigit() else None
        criticite = (r["criticite"] or "").strip() or None

        anom_lib = 0
        anom_pa_manq = 0
        anom_pv_manq = 0
        anom_marge = 0
        marge_pcent = None

        if not libelle:
            anom_lib = 1
            JOURNAL.add("produits", "libelle", id_produit, "[LIBELLE_VIDE] Libellé absent ou vide")

        if prix_achat is None:
            anom_pa_manq = 1
            JOURNAL.add("produits", "prix_achat", id_produit, "[PRIX_ACHAT_MANQUANT] Prix d'achat manquant")
        if prix_vente is None:
            anom_pv_manq = 1
            JOURNAL.add("produits", "prix_vente", id_produit, "[PRIX_VENTE_MANQUANT] Prix de vente manquant")

        if prix_achat is not None and prix_vente is not None:
            marge_pcent = round(((prix_vente - prix_achat) / prix_vente) * 100, 2)
            if prix_vente < prix_achat:
                anom_marge = 1
                JOURNAL.add("produits", "marge", id_produit, "[MARGE_NEGATIVE] Prix de vente inférieur au prix d'achat")

        out.append((
            id_produit, libelle or f"Produit {id_produit}", cat, fabricant,
            prix_achat, prix_vente, duree, criticite, marge_pcent,
            anom_lib, anom_pa_manq, anom_pv_manq, anom_marge,
        ))
    conn.executemany(
        """INSERT INTO produits
           (id_produit, libelle, categorie, fabricant, prix_achat, prix_vente,
            duree_conservation_jours, criticite, marge_pcent,
            anomalie_libelle, anomalie_prix_achat_manquant,
            anomalie_prix_vente_manquant, anomalie_marge_negative)
           VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?)""",
        out,
    )
    conn.commit()


def migrate_fournisseurs(conn):
    rows = conn.execute("SELECT * FROM src_fournisseurs").fetchall()
    out = []
    for r in rows:
        out.append((
            normalize_id(r["id_fournisseur"]),
            (r["nom"] or "").strip(),
            (r["pays"] or "").strip(),
            int(r["delai_livraison_jours"]) if str(r["delai_livraison_jours"]).strip().isdigit() else None,
            clean_float(r["taux_service"]),
        ))
    conn.executemany(
        "INSERT INTO fournisseurs VALUES (?,?,?,?,?)", out
    )
    conn.commit()


def migrate_etablissements(conn):
    rows = conn.execute("SELECT * FROM src_etablissements").fetchall()
    out = []
    for r in rows:
        out.append((
            normalize_id(r["id_etablissement"]),
            (r["nom"] or "").strip(),
            (r["type_etablissement"] or "").strip(),
            (r["region"] or "").strip(),
            int(r["nb_lits"]) if str(r["nb_lits"]).strip().isdigit() else None,
        ))
    conn.executemany(
        "INSERT INTO etablissements VALUES (?,?,?,?,?)", out
    )
    conn.commit()


def migrate_commandes(conn):
    rows = conn.execute("SELECT * FROM src_commandes_clients").fetchall()
    by_id = defaultdict(list)
    for r in rows:
        by_id[normalize_id(r["id_commande"])].append(r)

    out = []
    for cmd_id, rs in by_id.items():
        # Détecte les contradictions (même id mais valeurs différentes)
        contradictions = False
        if len(rs) > 1:
            keys = ["id_etablissement", "date_commande", "montant_total", "urgence"]
            for k in keys:
                vals = {normalize_id(r[k]) if r[k] else None for r in rs}
                if len(vals) > 1:
                    contradictions = True
                    break
        if contradictions:
            JOURNAL.add(
                "commandes", "id_commande", cmd_id,
                "[DOUBLON_CONTRADICTOIRE] Identifiant dupliqué avec valeurs contradictoires"
            )

        # On conserve la première occurrence comme ligne canonique
        chosen = rs[0]
        id_etab = normalize_id(chosen["id_etablissement"])
        date_cmd = (chosen["date_commande"] or "").strip()
        date_iso = parse_date(date_cmd, fr_format=True)
        date_iso_str = date_iso.isoformat() if date_iso else None
        montant = clean_float(chosen["montant_total"])
        anom_montant = 0
        if montant is None:
            anom_montant = 1
            JOURNAL.add("commandes", "montant_total", cmd_id, "[MONTANT_MANQUANT] Montant total manquant")
        urgence_raw = (chosen["urgence"] or "").strip().lower()
        urgence = 1 if urgence_raw in ("oui", "yes", "1", "true") else 0

        out.append((
            cmd_id, id_etab, date_cmd, date_iso_str, montant, urgence,
            anom_montant, 1 if contradictions else 0,
        ))

    conn.executemany(
        """INSERT INTO commandes
           (id_commande, id_etablissement, date_commande, date_commande_iso,
            montant_total, urgence, anomalie_montant_manquant,
            anomalie_doublon_contradictoire)
           VALUES (?,?,?,?,?,?,?,?)""",
        out,
    )
    conn.commit()


def migrate_lignes(conn):
    rows = conn.execute("SELECT * FROM src_lignes_commande").fetchall()
    out = []
    commandes_ids = {r[0] for r in conn.execute("SELECT id_commande FROM commandes")}
    produits_ids = {r[0] for r in conn.execute("SELECT id_produit FROM produits")}

    for r in rows:
        id_ligne = normalize_id(r["id_ligne"])
        id_cmd = normalize_id(r["id_commande"])
        id_prod = normalize_id(r["id_produit"])
        qte_raw = str(r["quantite"]).strip()
        qte = int(qte_raw) if qte_raw.isdigit() else None

        if id_cmd not in commandes_ids:
            JOURNAL.add("lignes_commande", "id_commande", id_ligne, f"[FK_COMMANDE_INCONNUE] {id_cmd}")
            continue
        if id_prod not in produits_ids:
            JOURNAL.add("lignes_commande", "id_produit", id_ligne, f"[FK_PRODUIT_INCONNU] {id_prod}")
            continue
        if qte is None or qte <= 0:
            JOURNAL.add("lignes_commande", "quantite", id_ligne, "[QUANTITE_INVALIDE] Quantité invalide")
            continue

        out.append((id_ligne, id_cmd, id_prod, qte))

    conn.executemany(
        "INSERT INTO lignes_commande VALUES (?,?,?,?)", out
    )
    conn.commit()


def migrate_stocks(conn):
    rows = conn.execute("SELECT * FROM src_stocks").fetchall()
    out = []
    for r in rows:
        id_stock = normalize_id(r["id_stock"])
        id_entrepot = normalize_id(r["id_entrepot"])
        id_prod = normalize_id(r["id_produit"])
        date_stock = (r["date_stock"] or "").strip()
        date_iso = parse_date(date_stock)
        date_iso_str = date_iso.isoformat() if date_iso else None
        stock_disp = int(r["stock_disponible"]) if str(r["stock_disponible"]).strip().lstrip("-").isdigit() else None
        stock_sec = int(r["stock_securite"]) if str(r["stock_securite"]).strip().lstrip("-").isdigit() else None

        anom_neg = 0
        alerte_sous = 0
        if stock_disp is not None and stock_disp < 0:
            anom_neg = 1
            JOURNAL.add("stocks", "stock_disponible", id_stock, "[STOCK_NEGATIF] Stock disponible négatif")
        if stock_disp is not None and stock_sec is not None and stock_disp < stock_sec:
            alerte_sous = 1

        out.append((
            id_stock, id_entrepot, id_prod, date_stock, date_iso_str,
            stock_disp, stock_sec, anom_neg, alerte_sous,
        ))
    conn.executemany(
        """INSERT INTO stocks
           (id_stock, id_entrepot, id_produit, date_stock, date_stock_iso,
            stock_disponible, stock_securite, anomalie_stock_negatif,
            alerte_sous_securite)
           VALUES (?,?,?,?,?,?,?,?,?)""",
        out,
    )
    conn.commit()


def migrate_ruptures(conn):
    rows = conn.execute("SELECT * FROM src_ruptures").fetchall()
    out = []
    for r in rows:
        id_rupt = normalize_id(r["id_rupture"])
        id_prod = normalize_id(r["id_produit"])
        id_entrepot = normalize_id(r["id_entrepot"])
        date_debut = parse_date(r["date_debut"])
        date_fin = parse_date(r["date_fin"])
        impact = clean_float(r["impact_estime_eur"])

        duree = None
        anom_date = 0
        if date_debut and date_fin:
            duree = (date_fin - date_debut).days
            if duree < 0:
                anom_date = 1
                JOURNAL.add("ruptures", "date_fin", id_rupt, "[DATE_FIN_AVANT_DEBUT] date_fin antérieure à date_debut")
                # Correction : on inverse pour le stockage opérationnel
                date_debut, date_fin = date_fin, date_debut
                duree = (date_fin - date_debut).days

        out.append((
            id_rupt, id_prod, id_entrepot,
            r["date_debut"].strip() if r["date_debut"] else None,
            date_debut.isoformat() if date_debut else None,
            r["date_fin"].strip() if r["date_fin"] else None,
            date_fin.isoformat() if date_fin else None,
            duree, impact, anom_date,
        ))
    conn.executemany(
        """INSERT INTO ruptures
           (id_rupture, id_produit, id_entrepot, date_debut, date_debut_iso,
            date_fin, date_fin_iso, duree_jours, impact_estime_eur,
            anomalie_date_fin_avant_debut)
           VALUES (?,?,?,?,?,?,?,?,?,?)""",
        out,
    )
    conn.commit()


def migrate_peremptions(conn):
    rows = conn.execute("SELECT * FROM src_produits_perimes").fetchall()
    prix = {r["id_produit"]: r["prix_achat"] for r in conn.execute("SELECT id_produit, prix_achat FROM produits")}

    out = []
    for r in rows:
        id_per = normalize_id(r["id_peremption"])
        id_prod = normalize_id(r["id_produit"])
        date_per = parse_date(r["date_peremption"], fr_format=True)
        date_iso = date_per.isoformat() if date_per else None
        valeur = clean_float(r["valeur_detruite_eur"])
        qte_raw = str(r["quantite"]).strip()
        qte = int(qte_raw) if qte_raw.lstrip("-").isdigit() else None

        anom_qte_extreme = 0
        anom_valeur_manq = 0
        anom_qte_manq = 0
        valeur_calc = None

        if qte is None:
            anom_qte_manq = 1
            JOURNAL.add("peremptions", "quantite", id_per, "[QUANTITE_MANQUANTE] Quantité manquante")
        elif qte > QTE_PEREMPTION_MAX:
            anom_qte_extreme = 1
            JOURNAL.add("peremptions", "quantite", id_per, f"[QUANTITE_EXTREME] Quantité {qte} supérieure au seuil {QTE_PEREMPTION_MAX}")

        if valeur is None:
            anom_valeur_manq = 1
            JOURNAL.add("peremptions", "valeur_detruite_eur", id_per, "[VALEUR_MANQUANTE] Valeur détruite manquante")
            if qte is not None and id_prod in prix and prix[id_prod] is not None:
                valeur_calc = round(qte * prix[id_prod], 2)
        else:
            valeur_calc = valeur

        out.append((
            id_per, id_prod, r["date_peremption"].strip() if r["date_peremption"] else None,
            date_iso, valeur, qte, valeur_calc,
            anom_qte_extreme, anom_valeur_manq, anom_qte_manq,
        ))
    conn.executemany(
        """INSERT INTO peremptions
           (id_peremption, id_produit, date_peremption, date_peremption_iso,
            valeur_detruite_eur, quantite, valeur_calculee_eur,
            anomalie_quantite_extreme, anomalie_valeur_manquante,
            anomalie_quantite_manquante)
           VALUES (?,?,?,?,?,?,?,?,?,?)""",
        out,
    )
    conn.commit()


# ---------------------------------------------------------------------------
# Intégrité référentielle
# ---------------------------------------------------------------------------

def check_fk(conn):
    """Vérifie et journalise les clés étrangères orphelines restantes."""
    checks = [
        ("commandes", "id_etablissement", "etablissements", "id_etablissement"),
        ("lignes_commande", "id_commande", "commandes", "id_commande"),
        ("lignes_commande", "id_produit", "produits", "id_produit"),
        ("stocks", "id_produit", "produits", "id_produit"),
        ("ruptures", "id_produit", "produits", "id_produit"),
        ("peremptions", "id_produit", "produits", "id_produit"),
    ]
    for src, scol, dst, dcol in checks:
        cur = conn.execute(
            f"""SELECT t.{scol} FROM {src} t
                LEFT JOIN {dst} d ON t.{scol} = d.{dcol}
                WHERE d.{dcol} IS NULL AND t.{scol} IS NOT NULL"""
        )
        for row in cur:
            JOURNAL.add(src, scol, row[0], f"[FK_ORPHELIN] {scol}={row[0]} absent de {dst}")


# ---------------------------------------------------------------------------
# Synthèse d'indicateurs
# ---------------------------------------------------------------------------

def compute_indicators(conn):
    # Montant total des commandes avec montant renseigné
    total_ca = conn.execute(
        "SELECT COALESCE(SUM(montant_total),0) FROM commandes WHERE montant_total IS NOT NULL"
    ).fetchone()[0]

    # Nombre de commandes urgentes
    urgentes = conn.execute(
        "SELECT COUNT(*) FROM commandes WHERE urgence = 1"
    ).fetchone()[0]

    # Stock disponible total
    stock_total = conn.execute(
        "SELECT COALESCE(SUM(stock_disponible),0) FROM stocks WHERE stock_disponible IS NOT NULL"
    ).fetchone()[0]

    # Alertes sous sécurité
    alertes_securite = conn.execute(
        "SELECT COUNT(*) FROM stocks WHERE alerte_sous_securite = 1"
    ).fetchone()[0]

    # Stocks négatifs
    stocks_neg = conn.execute(
        "SELECT COUNT(*) FROM stocks WHERE anomalie_stock_negatif = 1"
    ).fetchone()[0]

    # Impact cumulé des ruptures
    impact_ruptures = conn.execute(
        "SELECT COALESCE(SUM(impact_estime_eur),0) FROM ruptures WHERE impact_estime_eur IS NOT NULL"
    ).fetchone()[0]

    # Durée moyenne de rupture
    rupt_duree = conn.execute(
        "SELECT AVG(duree_jours) FROM ruptures WHERE duree_jours IS NOT NULL"
    ).fetchone()[0]

    # Valeur détruite observée et recalculée
    val_detruite = conn.execute(
        "SELECT COALESCE(SUM(valeur_detruite_eur),0) FROM peremptions WHERE valeur_detruite_eur IS NOT NULL"
    ).fetchone()[0]
    val_calc = conn.execute(
        "SELECT COALESCE(SUM(valeur_calculee_eur),0) FROM peremptions WHERE valeur_calculee_eur IS NOT NULL"
    ).fetchone()[0]

    # Anomalies par catégorie
    marge_neg = conn.execute(
        "SELECT COUNT(*) FROM produits WHERE anomalie_marge_negative = 1"
    ).fetchone()[0]
    prix_achat_manq = conn.execute(
        "SELECT COUNT(*) FROM produits WHERE anomalie_prix_achat_manquant = 1"
    ).fetchone()[0]
    qte_extreme = conn.execute(
        "SELECT COUNT(*) FROM peremptions WHERE anomalie_quantite_extreme = 1"
    ).fetchone()[0]

    indicators = [
        ("nb_commandes", conn.execute("SELECT COUNT(*) FROM commandes").fetchone()[0], "unité", "Commandes uniques après déduplication"),
        ("nb_lignes_commande", conn.execute("SELECT COUNT(*) FROM lignes_commande").fetchone()[0], "unité", "Lignes de commande rattachées à une commande et un produit connus"),
        ("montant_total_commandes", total_ca, "EUR", "Somme des montants totaux renseignés"),
        ("taux_commandes_urgentes", round(urgentes / conn.execute("SELECT COUNT(*) FROM commandes").fetchone()[0] * 100, 2), "%", "Part de commandes marquées urgentes"),
        ("stock_total_disponible", stock_total, "unités", "Somme des stocks disponibles"),
        ("alertes_sous_securite", alertes_securite, "unité", "Observations sous le stock de sécurité"),
        ("stocks_negatifs", stocks_neg, "unité", "Observations avec stock négatif"),
        ("nb_ruptures", conn.execute("SELECT COUNT(*) FROM ruptures").fetchone()[0], "unité", "Événements de rupture"),
        ("impact_estime_ruptures", round(impact_ruptures, 2), "EUR", "Impact estimé cumulé des ruptures"),
        ("duree_moyenne_rupture", round(rupt_duree or 0, 2), "jours", "Durée moyenne des ruptures"),
        ("nb_peremptions", conn.execute("SELECT COUNT(*) FROM peremptions").fetchone()[0], "unité", "Événements de péremption"),
        ("valeur_detruite_renseignee", round(val_detruite, 2), "EUR", "Valeur détruite renseignée"),
        ("valeur_detruite_recalculee", round(val_calc, 2), "EUR", "Valeur détruite recalculée (imputation)"),
        ("produits_marge_negative", marge_neg, "unité", "Produits avec prix de vente < prix d'achat"),
        ("produits_prix_achat_manquant", prix_achat_manq, "unité", "Produits sans prix d'achat"),
        ("peremptions_quantite_extreme", qte_extreme, "unité", "Péremptions avec quantité extrême"),
    ]
    conn.execute("DELETE FROM indicateurs_synthese")
    conn.executemany(
        "INSERT INTO indicateurs_synthese (indicateur, valeur, unite, commentaire) VALUES (?,?,?,?)",
        indicators,
    )
    conn.commit()


# ---------------------------------------------------------------------------
# Rapport
# ---------------------------------------------------------------------------

def write_report(conn):
    by_table, by_type = JOURNAL.comptage()
    total_anomalies = len(JOURNAL.rows)

    with open(REPORT_PATH, "w", encoding="utf-8") as f:
        f.write("=" * 70 + "\n")
        f.write("RAPPORT DE MIGRATION MedistockDB -> SQLite opérationnel\n")
        f.write("=" * 70 + "\n\n")

        f.write(f"Base source : {SRC_DIR}\n")
        f.write(f"Base opérationnelle : {DB_PATH}\n")
        f.write(f"Date d'exécution : {datetime.now().isoformat()}\n\n")

        f.write("VOLUMÉTRIE SOURCE\n")
        f.write("-" * 70 + "\n")
        for table in CSV_FILES:
            count = conn.execute(f"SELECT COUNT(*) FROM {table}").fetchone()[0]
            f.write(f"{table:<35} {count:>10} lignes\n")
        f.write("\n")

        f.write("VOLUMÉTRIE OPÉRATIONNELLE\n")
        f.write("-" * 70 + "\n")
        for table in [
            "produits", "fournisseurs", "etablissements", "commandes",
            "lignes_commande", "stocks", "ruptures", "peremptions",
        ]:
            count = conn.execute(f"SELECT COUNT(*) FROM {table}").fetchone()[0]
            f.write(f"{table:<35} {count:>10} lignes\n")
        f.write("\n")

        f.write("ANOMALIES DÉTECTÉES\n")
        f.write("-" * 70 + "\n")
        f.write(f"Nombre total d'anomalies : {total_anomalies}\n\n")
        f.write("Par table :\n")
        for table, nb in sorted(by_table.items(), key=lambda x: -x[1]):
            f.write(f"  {table:<30} {nb:>6}\n")
        f.write("\nPar type :\n")
        for typ, nb in sorted(by_type.items(), key=lambda x: -x[1]):
            f.write(f"  {typ:<30} {nb:>6}\n")
        f.write("\n")

        f.write("INDICATEURS CLÉS\n")
        f.write("-" * 70 + "\n")
        for ind, val, unit, comment in conn.execute(
            "SELECT indicateur, valeur, unite, commentaire FROM indicateurs_synthese ORDER BY indicateur"
        ):
            val_fmt = f"{val:,.2f}".replace(",", " ") if isinstance(val, float) else str(val)
            f.write(f"{ind:<35} {val_fmt:>15} {unit:<8}  {comment}\n")
        f.write("\n")

        f.write("EXEMPLES D'ANOMALIES\n")
        f.write("-" * 70 + "\n")
        for table, champ, ligne, msg in JOURNAL.rows[:30]:
            f.write(f"  [{table}] {champ} id={ligne} -> {msg}\n")
        if total_anomalies > 30:
            f.write(f"  ... et {total_anomalies - 30} anomalies supplémentaires dans qualite_journal.\n")
        f.write("\n")

        f.write("VALIDATION DES CLÉS ÉTRANGÈRES\n")
        f.write("-" * 70 + "\n")
        checks = [
            ("commandes", "id_etablissement", "etablissements", "id_etablissement"),
            ("lignes_commande", "id_commande", "commandes", "id_commande"),
            ("lignes_commande", "id_produit", "produits", "id_produit"),
            ("stocks", "id_produit", "produits", "id_produit"),
            ("ruptures", "id_produit", "produits", "id_produit"),
            ("peremptions", "id_produit", "produits", "id_produit"),
        ]
        for src, scol, dst, dcol in checks:
            nb = conn.execute(
                f"""SELECT COUNT(*) FROM {src} t
                    LEFT JOIN {dst} d ON t.{scol} = d.{dcol}
                    WHERE d.{dcol} IS NULL AND t.{scol} IS NOT NULL"""
            ).fetchone()[0]
            status = "OK" if nb == 0 else f"{nb} orphelins"
            f.write(f"  {src}.{scol} -> {dst}.{dcol} : {status}\n")
        f.write("\nFIN DU RAPPORT\n")


# ---------------------------------------------------------------------------
# Point d'entrée
# ---------------------------------------------------------------------------

def main():
    if not os.path.isdir(SRC_DIR):
        raise FileNotFoundError(f"Répertoire source introuvable : {SRC_DIR}")

    os.makedirs(os.path.dirname(DB_PATH), exist_ok=True)
    if os.path.exists(DB_PATH):
        os.remove(DB_PATH)

    conn = sqlite3.connect(DB_PATH)
    conn.row_factory = sqlite3.Row
    conn.execute("PRAGMA foreign_keys = ON")
    conn.executescript(DDL)

    print("Chargement des sources...")
    load_sources(conn)

    print("Migration nettoyée : produits, fournisseurs, établissements...")
    migrate_produits(conn)
    migrate_fournisseurs(conn)
    migrate_etablissements(conn)

    print("Migration nettoyée : commandes, lignes, stocks, ruptures, péremptions...")
    migrate_commandes(conn)
    migrate_lignes(conn)
    migrate_stocks(conn)
    migrate_ruptures(conn)
    migrate_peremptions(conn)

    print("Contrôle d'intégrité référentielle...")
    check_fk(conn)

    print("Calcul des indicateurs de synthèse...")
    compute_indicators(conn)

    print("Écriture du journal qualité...")
    conn.executemany(
        "INSERT INTO qualite_journal (table_concernee, champ, id_ligne, message) VALUES (?,?,?,?)",
        JOURNAL.rows,
    )
    conn.commit()

    print("Génération du rapport...")
    write_report(conn)

    conn.close()
    print(f"\nMigration terminée avec succès.")
    print(f"Base opérationnelle : {DB_PATH}")
    print(f"Rapport qualité : {REPORT_PATH}")


if __name__ == "__main__":
    main()
