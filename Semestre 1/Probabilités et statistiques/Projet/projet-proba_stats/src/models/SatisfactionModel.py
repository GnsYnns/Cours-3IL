import pandas as pd
import numpy as np
import scipy.stats as stats


class SatisfactionModel:
    def __init__(self, reviews_df):
        # On stocke le dataframe et on nettoie directement la colonne cible
        self.df = reviews_df.dropna(subset=["review_score"])
        self.scores = self.df["review_score"]

    def get_descriptive_stats(self):
        """Calcule les paramètres de position et de dispersion pour la satisfaction."""
        return {
            "moyenne": float(self.scores.mean()),
            "mediane": float(self.scores.median()),
            "ecart_type": float(self.scores.std()),
            "variance": float(self.scores.var()),
            "min": float(self.scores.min()),
            "max": float(self.scores.max()),
            "q1": float(self.scores.quantile(0.25)),
            "q3": float(self.scores.quantile(0.75)),
        }

    def get_distribution(self):
        """Prépare les données pour un diagramme en barres (répartition des notes de 1 à 5)."""
        distribution = self.scores.value_counts().sort_index().to_dict()
        return [{"score": k, "count": v} for k, v in distribution.items()]

    def get_estimations(self, sample_size=1000):
        """Réalise des estimations sur un échantillon aléatoire avec intervalles de confiance."""
        # Population complète
        pop_mean = float(self.scores.mean())

        # Tirage aléatoire de l'échantillon
        sample = self.scores.sample(n=sample_size, random_state=42)
        sample_mean = float(sample.mean())
        sample_std_err = stats.sem(sample)

        # Calcul des intervalles de confiance (T de Student car on estime la variance)
        degrees_of_freedom = sample_size - 1

        ci_95 = stats.t.interval(
            0.95, df=degrees_of_freedom, loc=sample_mean, scale=sample_std_err
        )
        ci_99 = stats.t.interval(
            0.99, df=degrees_of_freedom, loc=sample_mean, scale=sample_std_err
        )

        return {
            "population_vraie_moyenne": pop_mean,
            "echantillon_taille": sample_size,
            "echantillon_moyenne": sample_mean,
            "intervalle_confiance_95": (float(ci_95[0]), float(ci_95[1])),
            "intervalle_confiance_99": (float(ci_99[0]), float(ci_99[1])),
        }

    def getData(self):
        """Retourne toutes les données structurées pour le DataController."""
        return {
            "statistiques_descriptives": self.get_descriptive_stats(),
            "repartition_notes": self.get_distribution(),
            "estimations": self.get_estimations(),
        }
