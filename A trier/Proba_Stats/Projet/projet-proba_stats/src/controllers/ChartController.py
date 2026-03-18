import matplotlib.pyplot as plt
import seaborn as sns
import os
import pandas as pd


class ChartController:
    def __init__(self, output_dir="output/figures"):
        self.output_dir = output_dir
        os.makedirs(self.output_dir, exist_ok=True)

    def generate_distance_chart(self, chart_data):
        df = pd.DataFrame(chart_data)
        plt.figure(figsize=(10, 6))
        # Pointplot : trace des points reliés et calcule automatiquement les barres d'erreur (capsize ajoute les tirets)
        sns.pointplot(
            data=df,
            x="distance_range",
            y="review_score",
            color="#3498db",
            capsize=0.1,
            errorbar="sd",  # "sd" pour l'écart-type, ou "ci" pour l'intervalle de confiance (par défaut)
        )

        plt.title("Score de satisfaction moyen selon la distance avec variabilité")
        plt.xlabel("Distance (km)")
        plt.ylabel("Note (sur 5)")
        plt.ylim(1, 5)

        filepath = os.path.join(self.output_dir, "distance_chart.png")
        plt.savefig(filepath, bbox_inches="tight")
        plt.close()
        return filepath

    def generate_period_chart(self, period_data):
        df = pd.DataFrame(period_data)

        plt.figure(figsize=(12, 6))
        # Lineplot : connecte les points chronologiques
        sns.lineplot(
            data=df,
            x="purchase_period",
            y="average_score",
            marker="o",  # Ajoute des points sur la ligne
            color="#e74c3c",
            linewidth=2.5,
        )

        plt.title("Évolution de la satisfaction selon les périodes de l'année")
        plt.xlabel("Période d'achat")
        plt.ylabel("Note moyenne (sur 5)")
        plt.xticks(rotation=45)
        plt.ylim(1, 5)

        filepath = os.path.join(self.output_dir, "period_chart.png")
        plt.savefig(filepath, bbox_inches="tight")
        plt.close()
        return filepath

    def generate_weight_chart(self, weight_data):
        df = pd.DataFrame(weight_data)

        plt.figure(figsize=(10, 6))
        # Boxplot : Idéal pour voir la chute de la médiane et la dispersion
        sns.boxplot(
            data=df,
            x="weight_range",
            y="review_score",
            palette="magma",
            showmeans=True,  # Optionnel : ajoute un petit marqueur pour la moyenne en plus de la médiane
            meanprops={
                "marker": "o",
                "markerfacecolor": "white",
                "markeredgecolor": "black",
            },
        )

        plt.title("Distribution de la satisfaction selon les plages de poids")
        plt.xlabel("Plage de poids (kg)")
        plt.ylabel("Note de satisfaction (sur 5)")
        plt.ylim(0.5, 5.5)

        filepath = os.path.join(self.output_dir, "weight_chart.png")
        plt.savefig(filepath, bbox_inches="tight")
        plt.close()
        return filepath

    def generate_category_chart(self, category_data):
        # On ne garde que les 10 meilleurs et les 10 pires pour la lisibilité
        if len(category_data) > 20:
            top_10 = category_data[:10]
            bottom_10 = category_data[-10:]
            data_to_plot = top_10 + bottom_10
        else:
            data_to_plot = category_data

        categories = [item["product_category_name_english"] for item in data_to_plot]
        scores = [item["average_score"] for item in data_to_plot]

        plt.figure(figsize=(14, 8))  # Graphique plus grand
        sns.barplot(
            x=scores, y=categories, hue=categories, palette="coolwarm", legend=False
        )

        plt.title("Top 10 et Flop 10 des catégories de produits selon la satisfaction")
        plt.xlabel("Note moyenne (sur 5)")
        plt.ylabel("Catégorie de produit")
        plt.xlim(1, 5)  # Note sur 5
        filepath = os.path.join(self.output_dir, "category_chart.png")
        plt.savefig(filepath, bbox_inches="tight")
        plt.close()
        return filepath

    def generate_duration_boxplot(self, duration_data):
        plt.figure(figsize=(10, 6))
        sns.boxplot(
            x="delivery_duration",
            y="satisfaction_score",
            data=duration_data,
            palette="coolwarm",
        )
        plt.title("Distribution des scores de satisfaction selon la durée de livraison")
        plt.xlabel("Durée de livraison (jours)")
        plt.ylabel("Note de satisfaction (sur 5)")
        filepath = os.path.join(self.output_dir, "duration_boxplot.png")
        plt.savefig(filepath, bbox_inches="tight")
        plt.close()
        return filepath

    def generate_duration_boxplot(self, duration_data):
        import pandas as pd  # Import rapide si nécessaire

        plt.figure(figsize=(10, 6))
        # On convertit notre liste de dictionnaires en DataFrame pour Seaborn
        df_plot = pd.DataFrame(duration_data)

        sns.boxplot(
            x="satisfaction_score",  # Score en X pour l'avoir à l'horizontale (plus lisible)
            y="delivery_duration",  # Durée en Y
            data=df_plot,
            palette="coolwarm",
            hue="satisfaction_score",
            legend=False,
        )
        plt.title("Distribution de la durée de livraison selon la note de satisfaction")
        plt.xlabel("Note de satisfaction (sur 5)")
        plt.ylabel("Durée de livraison (jours)")
        # On limite l'axe Y pour éviter que les valeurs extrêmes écrasent le graphique
        plt.ylim(0, 60)

        filepath = os.path.join(self.output_dir, "duration_boxplot.png")
        plt.savefig(filepath, bbox_inches="tight")
        plt.close()
        return filepath
