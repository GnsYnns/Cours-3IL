import pandas as pd
import numpy as np
import scipy.stats as stats


class OrderPeriodModel:
    def __init__(self, reviews_df, orders_df):
        # 1. Fusionner les commandes et les avis via order_id
        df = pd.merge(orders_df, reviews_df, on="order_id", how="inner")

        # 2. Convertir la date d'achat en format datetime
        df["order_purchase_timestamp"] = pd.to_datetime(df["order_purchase_timestamp"])

        # 3. Nettoyer les données (garder uniquement les lignes avec une date et une note valides)
        self.df = df.dropna(subset=["order_purchase_timestamp", "review_score"]).copy()

        # 4. Appliquer la catégorisation des périodes
        self.df["purchase_period"] = self.df["order_purchase_timestamp"].apply(
            self.categorize_period
        )

    def categorize_period(self, date):
        """Associe une date à une période d'achat typique au Brésil."""
        month = date.month
        day = date.day

        # Carnaval (Approximatif : Février)
        if month == 2:
            return "Carnaval"
        # Pâques (Approximatif : Mars/Avril selon les années, on simplifie à Avril)
        elif month == 4:
            return "Pâques"
        # Fête des Mères (Mai)
        elif month == 5:
            return "Fête des Mères"
        # Saint-Valentin Brésilienne (Dia dos Namorados - 12 Juin, on prend début juin)
        elif month == 6 and day <= 12:
            return "Saint-Valentin (BR)"
        # Fête des Pères (Août)
        elif month == 8:
            return "Fête des Pères"
        # Fête des Enfants (Dia das Crianças - 12 Octobre)
        elif month == 10 and day <= 12:
            return "Fête des Enfants"
        # Black Friday (Novembre, souvent la 2ème quinzaine)
        elif month == 11 and day >= 15:
            return "Black Friday"
        # Noël (Décembre jusqu'au 25)
        elif month == 12 and day <= 25:
            return "Noël"
        else:
            return "Période Normale"

    def get_period_distribution(self):
        """Calcule le score moyen par période avec un tri chronologique pour le Lineplot."""
        grouped = (
            self.df.groupby("purchase_period")
            .agg(
                order_count=("review_score", "count"),
                average_score=("review_score", "mean"),
                std_dev=("review_score", "std"),
            )
            .reset_index()
        )

        # Ordre chronologique logique pour le graphique linéaire
        period_order = [
            "Carnaval",
            "Pâques",
            "Fête des Mères",
            "Saint-Valentin (BR)",
            "Fête des Pères",
            "Fête des Enfants",
            "Black Friday",
            "Noël",
            "Période Normale",
        ]

        grouped["purchase_period"] = pd.Categorical(
            grouped["purchase_period"], categories=period_order, ordered=True
        )
        grouped = grouped.sort_values("purchase_period")

        return grouped.to_dict("records")

    def get_test_student_festif_vs_normal(self):
        """Test statistique : Les clients sont-ils moins satisfaits pendant les rushs des fêtes ?"""
        # Séparer en deux groupes : Période Normale vs Toutes les périodes festives
        groupe_normal = self.df[self.df["purchase_period"] == "Période Normale"][
            "review_score"
        ]
        groupe_festif = self.df[self.df["purchase_period"] != "Période Normale"][
            "review_score"
        ]

        # Test T de Welch (car les variances et tailles d'échantillons sont probablement différentes)
        t_stat, p_value = stats.ttest_ind(groupe_normal, groupe_festif, equal_var=False)

        return {
            "explication": "Comparaison de la satisfaction : Périodes Festives vs Périodes Normales",
            "moyenne_normale": float(groupe_normal.mean()),
            "moyenne_festive": float(groupe_festif.mean()),
            "t_statistic": float(t_stat),
            "p_value": float(p_value),
        }

    def get_test_student_black_friday(self):
        """Test statistique ciblé sur le Black Friday (gros rush logistique connu)."""
        groupe_bf = self.df[self.df["purchase_period"] == "Black Friday"][
            "review_score"
        ]
        groupe_autres = self.df[self.df["purchase_period"] != "Black Friday"][
            "review_score"
        ]

        t_stat, p_value = stats.ttest_ind(groupe_bf, groupe_autres, equal_var=False)

        return {
            "explication": "Comparaison de la satisfaction : Black Friday vs Reste de l'année",
            "moyenne_black_friday": (
                float(groupe_bf.mean()) if not groupe_bf.empty else None
            ),
            "moyenne_autres": float(groupe_autres.mean()),
            "t_statistic": float(t_stat),
            "p_value": float(p_value),
        }

    def getData(self):
        """Assemble les données pour le DataController."""
        return {
            "repartition_par_periode": self.get_period_distribution(),
            "test_statistique_global": self.get_test_student_festif_vs_normal(),
            "test_statistique_black_friday": self.get_test_student_black_friday(),
        }
