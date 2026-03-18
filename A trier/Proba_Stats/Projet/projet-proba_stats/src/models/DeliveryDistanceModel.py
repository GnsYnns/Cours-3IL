import pandas as pd
import numpy as np
import scipy.stats as stats


class DeliveryDistanceModel:
    def __init__(
        self, reviews_df, orders_df, customers_df, sellers_df, geolocation_df, items_df
    ):
        # 1. Agréger la géolocalisation (un code postal peut avoir plusieurs coordonnées, on prend la moyenne)
        geo_grouped = (
            geolocation_df.groupby("geolocation_zip_code_prefix")[
                ["geolocation_lat", "geolocation_lng"]
            ]
            .mean()
            .reset_index()
        )

        # 2. Joindre les commandes, avis, clients, items et vendeurs
        df = pd.merge(orders_df, reviews_df, on="order_id", how="inner")
        df = pd.merge(df, customers_df, on="customer_id", how="inner")
        df = pd.merge(df, items_df, on="order_id", how="inner")
        df = pd.merge(df, sellers_df, on="seller_id", how="inner")

        # 3. Ajouter les coordonnées du client
        df = pd.merge(
            df,
            geo_grouped,
            left_on="customer_zip_code_prefix",
            right_on="geolocation_zip_code_prefix",
            how="left",
        )
        df = df.rename(
            columns={
                "geolocation_lat": "customer_lat",
                "geolocation_lng": "customer_lng",
            }
        )

        # 4. Ajouter les coordonnées du vendeur
        df = pd.merge(
            df,
            geo_grouped,
            left_on="seller_zip_code_prefix",
            right_on="geolocation_zip_code_prefix",
            how="left",
        )
        df = df.rename(
            columns={"geolocation_lat": "seller_lat", "geolocation_lng": "seller_lng"}
        )

        # 5. Calculer la distance de Haversine vectorisée (plus rapide sur Pandas)
        df["delivery_distance_km"] = self.haversine_distance(
            df["customer_lat"], df["customer_lng"], df["seller_lat"], df["seller_lng"]
        )

        # 6. Nettoyer les données (supprimer les NaN)
        self.df = df.dropna(subset=["delivery_distance_km", "review_score"])

    def haversine_distance(self, lat1, lon1, lat2, lon2):
        """Calcule la distance en km entre deux points GPS sur la Terre."""
        R = 6371.0  # Rayon de la Terre en km
        # Conversion en radians
        lat1, lon1, lat2, lon2 = map(np.radians, [lat1, lon1, lat2, lon2])
        dlat = lat2 - lat1
        dlon = lon2 - lon1
        # Formule de Haversine
        a = (
            np.sin(dlat / 2.0) ** 2
            + np.cos(lat1) * np.cos(lat2) * np.sin(dlon / 2.0) ** 2
        )
        c = 2 * np.arctan2(np.sqrt(a), np.sqrt(1 - a))
        return R * c

    def get_descriptive_stats(self):
        distance = self.df["delivery_distance_km"]
        return {
            "moyenne": float(distance.mean()),
            "mediane": float(distance.median()),
            "ecart_type": float(distance.std()),
            "variance": float(distance.var()),
            "min": float(distance.min()),
            "max": float(distance.max()),
            "q1": float(distance.quantile(0.25)),
            "q3": float(distance.quantile(0.75)),
        }

    def get_estimations(self, sample_size=1000):
        distance = self.df["delivery_distance_km"]
        pop_mean = float(distance.mean())

        # Échantillonnage
        sample = distance.sample(n=sample_size, random_state=42)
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

    def get_correlation_and_test(self):
        # Corrélation de Pearson
        correlation, p_value_corr = stats.pearsonr(
            self.df["delivery_distance_km"], self.df["review_score"]
        )

        # Test de Student : Comparaison satisfaction (courtes distances vs longues distances)
        mediane_dist = self.df["delivery_distance_km"].median()
        courtes_distances = self.df[self.df["delivery_distance_km"] <= mediane_dist][
            "review_score"
        ]
        longues_distances = self.df[self.df["delivery_distance_km"] > mediane_dist][
            "review_score"
        ]

        # Test T de Welch
        t_stat, p_value_ttest = stats.ttest_ind(
            courtes_distances, longues_distances, equal_var=False
        )

        return {
            "correlation_distance_satisfaction": float(correlation),
            "test_student_distance": {
                "explication": "Satisfaction : courtes distances (<= médiane) vs longues distances (> médiane)",
                "moyenne_satisfaction_courtes": float(courtes_distances.mean()),
                "moyenne_satisfaction_longues": float(longues_distances.mean()),
                "t_statistic": float(t_stat),
                "p_value": float(p_value_ttest),
            },
        }

    def get_distribution_for_chart(self):
        """Assigne des tranches de distance et retourne les données brutes pour le Pointplot."""
        bins = [0, 50, 100, 250, 500, 1000, 2000, np.inf]
        labels = [
            "0-50",
            "50-100",
            "100-250",
            "250-500",
            "500-1000",
            "1000-2000",
            "2000+",
        ]

        self.df["distance_range"] = pd.cut(
            self.df["delivery_distance_km"], bins=bins, labels=labels, right=False
        )

        # On retourne les données brutes (tranche et score) sans les grouper par moyenne
        # pour que Seaborn puisse calculer l'écart-type/les barres d'erreur
        return self.df[["distance_range", "review_score"]].dropna().to_dict("records")

    def getData(self):
        return {
            "statistiques_descriptives": self.get_descriptive_stats(),
            "estimations": self.get_estimations(),
            "analyse_bivariee": self.get_correlation_and_test(),
            "donnees_graphique_repartition": self.get_distribution_for_chart(),
        }
