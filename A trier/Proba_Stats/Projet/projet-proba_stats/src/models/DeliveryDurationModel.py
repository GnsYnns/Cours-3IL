import pandas as pd
import numpy as np
import scipy.stats as stats


class DeliveryDurationModel:
    def __init__(self, reviews_df, orders_df):
        # 1. Fusionner les commandes et les avis grâce à order_id
        df = pd.merge(orders_df, reviews_df, on="order_id", how="inner")

        # 2. Convertir les chaînes de caractères en objets Date de Pandas
        df["order_purchase_timestamp"] = pd.to_datetime(df["order_purchase_timestamp"])
        df["order_delivered_customer_date"] = pd.to_datetime(
            df["order_delivered_customer_date"]
        )

        # 3. Calculer la durée de livraison (en jours pour que ce soit lisible)
        df["delivery_duration"] = (
            df["order_delivered_customer_date"] - df["order_purchase_timestamp"]
        ).dt.total_seconds() / (24 * 3600)

        # 4. Nettoyer les données (supprimer les lignes où la durée ou la note manque)
        self.df = df.dropna(subset=["delivery_duration", "review_score"])

    def get_descriptive_stats(self):
        """Calcule les statistiques descriptives de la durée de livraison."""
        duration = self.df["delivery_duration"]
        return {
            "moyenne": float(duration.mean()),
            "mediane": float(duration.median()),
            "ecart_type": float(duration.std()),
            "variance": float(duration.var()),
            "min": float(duration.min()),
            "max": float(duration.max()),
            "q1": float(duration.quantile(0.25)),
            "q3": float(duration.quantile(0.75)),
        }

    def get_estimations(self, sample_size=1000):
        """Réalise les estimations par intervalle de confiance sur un échantillon."""
        duration = self.df["delivery_duration"]
        pop_mean = float(duration.mean())

        # Tirage de l'échantillon
        sample = duration.sample(n=sample_size, random_state=42)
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
        """Calcule la corrélation et réalise un test de Student."""
        # Corrélation classique (Pearson)
        correlation, p_value_corr = stats.pearsonr(
            self.df["delivery_duration"], self.df["review_score"]
        )

        # Test T de Student : Comparaison des moyennes de satisfaction
        # On divise les livraisons en deux groupes : plus rapides que la médiane vs plus lentes
        mediane_duree = self.df["delivery_duration"].median()
        rapides = self.df[self.df["delivery_duration"] <= mediane_duree]["review_score"]
        lentes = self.df[self.df["delivery_duration"] > mediane_duree]["review_score"]

        # equal_var=False applique le test de Welch (plus robuste si les variances diffèrent)
        t_stat, p_value_ttest = stats.ttest_ind(rapides, lentes, equal_var=False)

        return {
            "correlation_duree_satisfaction": float(correlation),
            "test_student_comparaison_vitesse": {
                "explication": "Comparaison de la satisfaction : livraisons rapides (<= médiane) vs lentes (> médiane)",
                "moyenne_satisfaction_rapides": float(rapides.mean()),
                "moyenne_satisfaction_lentes": float(lentes.mean()),
                "t_statistic": float(t_stat),
                "p_value": float(p_value_ttest),
            },
        }

    def get_data_for_boxplot(self):
        """Retourne les données brutes pour tracer un boxplot de la satisfaction selon la durée."""
        # On ne garde que les deux colonnes utiles pour alléger la mémoire
        df_subset = self.df[["delivery_duration", "review_score"]].copy()
        df_subset.rename(columns={"review_score": "satisfaction_score"}, inplace=True)
        return df_subset.to_dict("records")

    def getData(self):
        """Assemble les données pour le DataController."""
        return {
            "statistiques_descriptives": self.get_descriptive_stats(),
            "estimations": self.get_estimations(),
            "analyse_bivariee": self.get_correlation_and_test(),
            "donnees_graphique_duree": self.get_data_for_boxplot(),  # <-- Ligne ajoutée
        }
