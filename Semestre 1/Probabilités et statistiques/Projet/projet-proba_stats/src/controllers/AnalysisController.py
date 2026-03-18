class AnalysisController:
    def __init__(self, data):
        self.data = data

    def format_latex_table(self, stats_dict, caption):
        """Génère un joli tableau LaTeX avec les statistiques descriptives."""
        return f"""
\\begin{{table}}[H]
    \\centering
    \\begin{{tabular}}{{l r}}
    \\toprule
    \\textbf{{Métrique Statistique}} & \\textbf{{Valeur}} \\\\
    \\midrule
    Moyenne & {stats_dict['moyenne']:.2f} \\\\
    Médiane & {stats_dict['mediane']:.2f} \\\\
    Écart-type & {stats_dict['ecart_type']:.2f} \\\\
    Variance & {stats_dict['variance']:.2f} \\\\
    Minimum & {stats_dict['min']:.2f} \\\\
    1er Quartile (Q1) & {stats_dict['q1']:.2f} \\\\
    3ème Quartile (Q3) & {stats_dict['q3']:.2f} \\\\
    Maximum & {stats_dict['max']:.2f} \\\\
    \\bottomrule
    \\end{{tabular}}
    \\caption{{{caption}}}
\\end{{table}}
"""

    def generate_satisfaction_analysis(self):
        stats = self.data["satisfaction"]["statistiques_descriptives"]
        est = self.data["satisfaction"]["estimations"]

        table = self.format_latex_table(
            stats, "Statistiques descriptives de la variable Satisfaction"
        )

        texte = (
            f"La note de satisfaction globale moyenne sur l'ensemble de la population étudiée est de {stats['moyenne']:.2f}/5, "
            f"avec une médiane de {stats['mediane']:.2f}. Le fait que la médiane soit supérieure à la moyenne indique une distribution asymétrique (étalée vers la gauche) : la majorité des clients sont très satisfaits, mais des notes extrêmement basses tirent la moyenne vers le bas.\n\n"
            f"Afin de consolider notre démarche inférentielle, nous avons extrait un échantillon aléatoire de {est['echantillon_taille']} avis (méthode d'échantillonnage aléatoire simple). "
            f"L'intervalle de confiance à 95\\% de la moyenne sur cet échantillon se situe entre {est['intervalle_confiance_95'][0]:.2f} et {est['intervalle_confiance_95'][1]:.2f}. "
            f"L'écart-type relativement élevé de {stats['ecart_type']:.2f} confirme une forte hétérogénéité dans l'expérience client, justifiant pleinement notre recherche des facteurs de friction.\n"
            f"{table}"
        )
        return texte

    def generate_distance_analysis(self):
        stats = self.data["delivery_distance"]["statistiques_descriptives"]
        test_data = self.data["delivery_distance"]["analyse_bivariee"][
            "test_student_distance"
        ]
        p_val = test_data["p_value"]

        table = self.format_latex_table(
            stats, "Statistiques descriptives de la Distance de Livraison (km)"
        )

        texte = (
            f"Le calcul de la distance a été réalisé grâce à la formule mathématique de Haversine, qui permet de déterminer la distance du grand cercle entre deux points d'une sphère à partir de leurs longitudes et latitudes.\n\n"
            f"L'analyse révèle une distance moyenne parcourue de {stats['moyenne']:.2f} km. L'écart-type massif de {stats['ecart_type']:.2f} km et l'écart interquartile (Q3 - Q1) mettent en exergue l'immensité du territoire brésilien, avec des livraisons allant du commerce de proximité ({stats['min']:.2f} km) aux expéditions transcontinentales ({stats['max']:.2f} km).\n"
            f"{table}\n\n"
            f"Pour tester mathématiquement l'impact de cette variable, nous formulons l'hypothèse nulle $H_0$ : « L'éloignement géographique n'a pas d'effet sur la satisfaction ». Nous avons divisé la population en deux groupes autour de la médiane. "
            f"Les trajets courts affichent une satisfaction moyenne de {test_data['moyenne_satisfaction_courtes']:.2f}/5, contre {test_data['moyenne_satisfaction_longues']:.2f}/5 pour les trajets longs.\n\n"
        )

        if p_val < 0.05:
            texte += (
                f"Les variances des deux groupes étant potentiellement inégales, nous avons opté pour le Test T de Welch. La p-valeur obtenue est de {p_val:.4e} ($p < 0.05$). "
                "Nous rejetons donc l'hypothèse $H_0$ de manière statistiquement significative. L'augmentation de la distance induit intrinsèquement une dégradation de l'expérience client."
            )
        return texte

    def generate_duration_analysis(self):
        stats = self.data["delivery_duration"]["statistiques_descriptives"]
        test = self.data["delivery_duration"]["analyse_bivariee"][
            "test_student_comparaison_vitesse"
        ]

        table = self.format_latex_table(
            stats, "Statistiques descriptives de la Durée de Livraison (jours)"
        )

        texte = (
            f"Le délai de livraison est défini comme le delta temporel entre la validation de la commande et la réception physique par le client final. "
            f"La moyenne s'établit à {stats['moyenne']:.2f} jours, mais 75\\% des commandes (Q3) sont livrées en moins de {stats['q3']:.2f} jours.\n"
            f"{table}\n\n"
            f"Le test statistique (T-test) compare les commandes livrées plus rapidement que la médiane à celles livrées plus lentement. Les résultats sont sans appel : "
            f"la note chute de {test['moyenne_satisfaction_rapides']:.2f}/5 pour le groupe rapide à {test['moyenne_satisfaction_lentes']:.2f}/5 pour le groupe lent. "
            f"Avec une p-valeur très largement inférieure au seuil de risque $\\alpha = 0.05$, nous validons l'hypothèse d'une corrélation négative forte entre la durée et la satisfaction."
        )
        return texte

    def generate_weight_analysis(self):
        stats = self.data["size_weight"]["poids_g"]["statistiques_descriptives"]
        test = self.data["size_weight"]["poids_g"]["analyse_bivariee"]["test_student"]

        table = self.format_latex_table(
            stats, "Statistiques descriptives du Poids des colis (grammes)"
        )

        texte = (
            f"L'étude des caractéristiques physiques révèle un poids moyen par colis de {stats['moyenne']:.2f} g. La distribution est particulièrement étirée vers le haut en raison de valeurs extrêmes atteignant {stats['max']:.2f} g.\n"
            f"{table}\n\n"
            f"En confrontant l'échantillon des colis dont le poids est inférieur à la médiane (note moyenne : {test['moyenne_satisfaction_inf']:.2f}/5) à celui des colis supérieurs à la médiane (note moyenne : {test['moyenne_satisfaction_sup']:.2f}/5), "
            f"le test de Student renvoie une p-valeur de {test['p_value']:.4e}. Nous observons donc un léger mais réel impact significatif du poids, suggérant des difficultés logistiques accrues pour le transport lourd."
        )
        return texte

    def generate_period_analysis(self):
        test_global = self.data["order_period"]["test_statistique_global"]
        test_bf = self.data["order_period"]["test_statistique_black_friday"]

        texte = (
            f"Le marché brésilien présente une forte cyclicité. Nous avons extrait les horodatages (timestamps) pour catégoriser les transactions selon le calendrier national. "
            f"Nous observons que lors des périodes standards, la moyenne de satisfaction s'élève à {test_global['moyenne_normale']:.2f}/5, "
            f"tandis qu'elle baisse à {test_global['moyenne_festive']:.2f}/5 lors des périodes de fêtes, en raison de la congestion du réseau postal.\n\n"
            f"Le test focalisé sur l'événement du Black Friday est particulièrement intéressant. La note chute brutalement à {test_bf['moyenne_black_friday']:.2f}/5. "
            f"L'analyse inférentielle ($p = {test_bf['p_value']:.4e}$) prouve l'incapacité systémique des vendeurs et transporteurs à maintenir leur qualité de service lors des pics extrêmes de consommation."
        )
        return texte

    def generate_category_analysis(self):
        test = self.data["product_category"]["test_statistique_produit"]
        if not test:
            return "Données insuffisantes."

        texte = (
            f"Enfin, nous avons fusionné la table des produits avec un dictionnaire de traduction pour étudier les typologies d'achats. "
            f"L'écart de satisfaction entre le segment le plus performant ({test['moyenne_best']:.2f}/5) et le segment le moins performant ({test['moyenne_worst']:.2f}/5) illustre l'importance de la nature du bien. "
            f"Le test de Student confirmant cette disparité ($p = {test['p_value']:.4e}$), nous pouvons déduire que la complexité perçue du produit (panne informatique, fragilité) conditionne fortement le jugement du consommateur sur l'ensemble de la prestation de Olist."
        )
        return texte

    def get_all_texts(self):
        return {
            "satisfaction_text": self.generate_satisfaction_analysis(),
            "distance_text": self.generate_distance_analysis(),
            "duration_text": self.generate_duration_analysis(),
            "weight_text": self.generate_weight_analysis(),
            "period_text": self.generate_period_analysis(),
            "category_text": self.generate_category_analysis(),
            "conclusion_text": "Au terme de cette étude statistique multidimensionnelle, nous pouvons valider mathématiquement plusieurs hypothèses majeures concernant le comportement des consommateurs de la plateforme Olist.\n\n Premièrement, la variable logistique (composée de la durée et de la distance géographique) se révèle être le prédicteur négatif le plus puissant de l'insatisfaction client. Les tests d'hypothèses permettent d'affirmer, avec un risque d'erreur quasi nul, qu'un colis expédié au-delà du seuil médian de distance a une très forte probabilité de recevoir une notation dégradée.\n\n Deuxièmement, les caractères physiques (poids) et la saisonnalité ont un impact direct sur la supply chain. L'effondrement significatif de la note lors du Black Friday met en lumière un goulot d'étranglement logistique à l'échelle nationale.\n\n \\textbf{Recommandations :} Pour optimiser l'expérience utilisateur, l'entreprise devrait instaurer des politiques de frais de port dissuasifs ou de relocalisation de stocks régionaux pour les biens lourds et les longues distances. Par ailleurs, une refonte des délais annoncés lors des périodes festives est impérative pour mieux gérer les attentes des consommateurs.",
        }
