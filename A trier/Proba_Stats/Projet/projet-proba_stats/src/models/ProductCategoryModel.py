import pandas as pd
import scipy.stats as stats


class ProductCategoryModel:
    def __init__(self, reviews_df, items_df, products_df, translation_df):
        # 1. Joindre les avis et les articles
        df = pd.merge(reviews_df, items_df, on="order_id", how="inner")

        # 2. Joindre les produits pour obtenir la catégorie en portugais
        df = pd.merge(df, products_df, on="product_id", how="inner")

        # 3. Joindre la table de traduction pour obtenir l'anglais
        df = pd.merge(df, translation_df, on="product_category_name", how="left")

        # 4. Nettoyer les données (supprimer les lignes sans catégorie anglaise ou sans note)
        self.df = df.dropna(subset=["product_category_name_english", "review_score"])

    def get_category_stats(self, min_orders=50):
        """
        Calcule la moyenne et le volume par catégorie en anglais.
        min_orders: On filtre les catégories avec trop peu de commandes pour éviter les anomalies statistiques.
        """
        grouped = (
            self.df.groupby("product_category_name_english")
            .agg(
                order_count=("review_score", "count"),
                average_score=("review_score", "mean"),
                std_dev=("review_score", "std"),
            )
            .reset_index()
        )

        # Filtrer et trier par note moyenne décroissante
        filtered = grouped[grouped["order_count"] >= min_orders]
        sorted_stats = filtered.sort_values(by="average_score", ascending=False)

        return sorted_stats.to_dict("records")

    def get_top_and_bottom_categories(self, n=5, min_orders=50):
        """Récupère les N meilleures et N pires catégories."""
        stats_list = self.get_category_stats(min_orders)
        if len(stats_list) < n * 2:
            return {"error": "Pas assez de catégories valides"}

        top_n = stats_list[:n]
        bottom_n = stats_list[-n:]

        return {"Top_Categories": top_n, "Bottom_Categories": bottom_n}

    def get_test_student_best_vs_worst(self, min_orders=50):
        """
        Test statistique : Compare la satisfaction de la meilleure catégorie (Top 1)
        avec la pire catégorie (Bottom 1) pour prouver que le type de produit impacte la note.
        """
        stats_list = self.get_category_stats(min_orders)
        if not stats_list:
            return None

        best_category_name = stats_list[0]["product_category_name_english"]
        worst_category_name = stats_list[-1]["product_category_name_english"]

        groupe_best = self.df[
            self.df["product_category_name_english"] == best_category_name
        ]["review_score"]
        groupe_worst = self.df[
            self.df["product_category_name_english"] == worst_category_name
        ]["review_score"]

        # Test T de Welch
        t_stat, p_value = stats.ttest_ind(groupe_best, groupe_worst, equal_var=False)

        return {
            "explication": f"Comparaison de la satisfaction : '{best_category_name}' (Meilleure) vs '{worst_category_name}' (Pire)",
            "moyenne_best": float(groupe_best.mean()),
            "moyenne_worst": float(groupe_worst.mean()),
            "t_statistic": float(t_stat),
            "p_value": float(p_value),
        }

    def getData(self):
        """Assemble les données pour le DataController."""
        return {
            "statistiques_par_categorie": self.get_category_stats(),
            "extremes": self.get_top_and_bottom_categories(n=5),
            "test_statistique_produit": self.get_test_student_best_vs_worst(),
        }
