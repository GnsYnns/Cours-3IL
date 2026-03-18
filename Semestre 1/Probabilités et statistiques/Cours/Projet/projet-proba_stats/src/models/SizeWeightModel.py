import pandas as pd
import numpy as np
import scipy.stats as stats


class SizeWeightModel:
    def __init__(self, reviews_df, orders_df, items_df, products_df):
        # 1. Joindre les avis et les articles de la commande (pont vers les produits)
        df = pd.merge(reviews_df, items_df, on="order_id", how="inner")

        # 2. Joindre les informations des produits
        df = pd.merge(df, products_df, on="product_id", how="inner")

        # 3. Calculer le volume en cm³ (Longueur x Largeur x Hauteur)
        df["product_volume_cm3"] = (
            df["product_length_cm"] * df["product_width_cm"] * df["product_height_cm"]
        )

        # 4. Nettoyer les données (supprimer les lignes où le poids, le volume ou la note manquent)
        self.df = df.dropna(
            subset=["product_weight_g", "product_volume_cm3", "review_score"]
        )

    def get_descriptive_stats(self, column_name):
        """Calcule les statistiques descriptives pour une colonne donnée (poids ou volume)."""
        data = self.df[column_name]
        return {
            "moyenne": float(data.mean()),
            "mediane": float(data.median()),
            "ecart_type": float(data.std()),
            "variance": float(data.var()),
            "min": float(data.min()),
            "max": float(data.max()),
            "q1": float(data.quantile(0.25)),
            "q3": float(data.quantile(0.75)),
        }

    def get_estimations(self, column_name, sample_size=1000):
        """Réalise les estimations par intervalle de confiance sur un échantillon."""
        data = self.df[column_name]
        pop_mean = float(data.mean())

        # Tirage de l'échantillon
        sample = data.sample(n=sample_size, random_state=42)
        sample_mean = float(sample.mean())
        sample_std_err = stats.sem(sample)

        # Intervalles de confiance (T de Student)
        df_freedom = sample_size - 1
        ci_95 = stats.t.interval(
            0.95, df=df_freedom, loc=sample_mean, scale=sample_std_err
        )
        ci_99 = stats.t.interval(
            0.99, df=df_freedom, loc=sample_mean, scale=sample_std_err
        )

        return {
            "population_vraie_moyenne": pop_mean,
            "echantillon_taille": sample_size,
            "echantillon_moyenne": sample_mean,
            "intervalle_confiance_95": (float(ci_95[0]), float(ci_95[1])),
            "intervalle_confiance_99": (float(ci_99[0]), float(ci_99[1])),
        }

    def get_correlation_and_test(self, column_name):
        """Calcule la corrélation et réalise un test de Student."""
        # Corrélation de Pearson
        correlation, p_value_corr = stats.pearsonr(
            self.df[column_name], self.df["review_score"]
        )

        # Test de Student : Comparaison satisfaction (petits/légers vs grands/lourds)
        mediane_val = self.df[column_name].median()
        groupe_inferieur = self.df[self.df[column_name] <= mediane_val]["review_score"]
        groupe_superieur = self.df[self.df[column_name] > mediane_val]["review_score"]

        # Test T de Welch
        t_stat, p_value_ttest = stats.ttest_ind(
            groupe_inferieur, groupe_superieur, equal_var=False
        )

        return {
            "correlation_satisfaction": float(correlation),
            "test_student": {
                "explication": f"Satisfaction : <= médiane vs > médiane pour {column_name}",
                "moyenne_satisfaction_inf": float(groupe_inferieur.mean()),
                "moyenne_satisfaction_sup": float(groupe_superieur.mean()),
                "t_statistic": float(t_stat),
                "p_value": float(p_value_ttest),
            },
        }

    def get_distribution_for_chart(self):
        """Crée des tranches de poids et retourne les données brutes pour un Boxplot."""
        bins = [0, 500, 1000, 2000, 5000, 10000, float("inf")]
        labels = ["0-0.5kg", "0.5-1kg", "1-2kg", "2-5kg", "5-10kg", "10kg+"]

        self.df["weight_range"] = pd.cut(
            self.df["product_weight_g"], bins=bins, labels=labels, right=False
        )

        # On retourne les scores bruts par tranche de poids sans les agréger (moyenner)
        # On utilise dropna() pour éviter des soucis d'affichage dans Seaborn
        return self.df[["weight_range", "review_score"]].dropna().to_dict("records")

    def getData(self):
        """Assemble les données pour le DataController."""
        return {
            "poids_g": {
                "statistiques_descriptives": self.get_descriptive_stats(
                    "product_weight_g"
                ),
                "estimations": self.get_estimations("product_weight_g"),
                "analyse_bivariee": self.get_correlation_and_test("product_weight_g"),
            },
            "volume_cm3": {
                "statistiques_descriptives": self.get_descriptive_stats(
                    "product_volume_cm3"
                ),
                "estimations": self.get_estimations("product_volume_cm3"),
                "analyse_bivariee": self.get_correlation_and_test("product_volume_cm3"),
                "donnees_graphique_repartition": self.get_distribution_for_chart(),
            },
        }
