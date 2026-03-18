import subprocess
import os


class ReportView:
    def __init__(self, texts, images, output_dir="output"):
        self.texts = texts
        self.images = images
        self.output_dir = output_dir

    def build_latex_content(self):
        # Petite fonction interne pour sécuriser l'insertion des images
        def insert_figure(image_key, caption, width="0.9"):
            chemin = self.images.get(image_key)
            if chemin:  # Si l'image existe dans le dictionnaire
                return f"""\\begin{{figure}}[H]
    \\centering
    \\includegraphics[width={width}\\textwidth]{{{chemin}}}
    \\caption{{{caption}}}
\\end{{figure}}"""
            return "% [Image non générée pour cette section]"

        latex = rf"""\documentclass[12pt, a4paper]{{article}}
\usepackage[utf8]{{inputenc}}
\usepackage[T1]{{fontenc}}
\usepackage[french]{{babel}}
\usepackage{{graphicx}}
\usepackage{{hyperref}}
\usepackage{{geometry}}
\usepackage{{booktabs}}
\usepackage{{float}}

\geometry{{margin=2.5cm}}
\renewcommand{{\baselinestretch}}{{1.3}}

\title{{\Huge \textbf{{Analyse Statistique de Données E-commerce}}\\\vspace{{1cm}}
\Large Étude multidimensionnelle des facteurs d'influence sur la satisfaction client (Olist Brésil)}}
\author{{\textbf{{Projet Probabilités \& Statistiques}} \\ Analyste de Données}}
\date{{\vspace{{1cm}} \today}}

\begin{{document}}

\maketitle
\thispagestyle{{empty}}
\newpage

\tableofcontents
\thispagestyle{{empty}}
\newpage

\section{{Contexte et Présentation du Jeu de Données}}
\subsection{{L'écosystème Olist}}
Les données étudiées proviennent de la base de données publique de Olist, la plus grande plateforme de mise en relation e-commerce du Brésil (marketplace). Le jeu de données englobe l'historique complet de transactions massives, impliquant des clients, des vendeurs professionnels, des produits, et des informations géospatiales.

\subsection{{Modélisation et Nettoyage des Données}}
L'architecture de la base de données relationnelle a nécessité des jointures complexes. Par exemple, pour obtenir la distance de livraison, nous avons croisé les tables \texttt{{orders}}, \texttt{{customers}}, \texttt{{sellers}}, et \texttt{{geolocation}}. Un travail de nettoyage des données (Data Cleaning) a été opéré via la bibliothèque Pandas afin de traiter les valeurs manquantes (NaN) et de normaliser les horodatages.


\setcounter{{page}}{{1}}

\section{{Introduction et Méthodologie}}
Ce rapport présente une analyse statistique approfondie des données issues de la plateforme de e-commerce brésilienne Olist. Conformément aux attentes du projet, l'objectif principal est de rendre intelligibles les comportements des consommateurs et d'identifier les facteurs logistiques et commerciaux influençant la note de satisfaction des clients.

\subsection{{Méthodologie Statistique}}
Pour mener à bien cette étude, nous avons défini la \textbf{{Satisfaction Client (score de 1 à 5)}} comme notre caractère principal. Nous l'avons mis en relation avec plusieurs caractères quantitatifs et qualitatifs de la base de données (durée, distance, poids, saisonnalité, catégories).

Les traitements ont été réalisés en langage Python. Des estimations par intervalle de confiance ont été réalisées sur des échantillons aléatoires avec des risques $\alpha = 0.05$ et $\alpha = 0.01$. Nous avons évalué les dépendances via des tests statistiques (Test T de Student).

\newpage
\section{{Analyse de la Variable Cible : La Satisfaction}}
Avant d'étudier les corrélations, il convient de caractériser notre population globale concernant la satisfaction client.
\vspace{{0.5cm}}

{self.texts.get('satisfaction_text', '')}

\newpage
\section{{Impact de la Durée de Livraison}}
La logistique est souvent le nerf de la guerre dans le commerce en ligne. Nous cherchons ici à vérifier statistiquement si un retard ou un temps d'attente prolongé impacte négativement la note finale laissée par l'acheteur.

\subsection{{Caractéristiques et Estimations}}
{self.texts.get('duration_text', '')}

{insert_figure('duration_chart', 'Distribution de la satisfaction selon la durée de livraison.', '0.8')}

\newpage
\section{{Impact de la Distance Vendeur-Client}}
Le Brésil étant un pays de taille continentale, l'éloignement géographique entre le vendeur et l'acheteur est un facteur de risque.

\subsection{{Analyse Bivariée et Test Statistique}}
{self.texts.get('distance_text', '')}

{insert_figure('distance_chart', 'Score moyen de satisfaction en fonction des tranches de distance parcourue.', '0.9')}

\newpage
\section{{Impact du Poids et du Volume des Colis}}
Les colis lourds ou volumineux sont plus complexes à manutentionner. L'hypothèse testée ici est de savoir si cette complexité se ressent sur l'état du produit à l'arrivée.

\subsection{{Résultats Statistiques}}
{self.texts.get('weight_text', '')}

{insert_figure('weight_chart', 'Satisfaction client selon les tranches de poids des commandes.', '0.9')}

\newpage
\section{{Analyse de la Saisonnalité (Périodes d'Achat)}}
Le comportement d'achat est fortement influencé par le calendrier. Nous avons catégorisé les commandes selon les fêtes majeures du Brésil.

\subsection{{Comparaison des Périodes}}
{self.texts.get('period_text', '')}

{insert_figure('period_chart', 'Score de satisfaction moyen selon les événements calendaires.', '0.9')}

\newpage
\section{{Influence de la Catégorie de Produit}}
Tous les produits ne génèrent pas les mêmes attentes.

\subsection{{Top et Flop des Catégories}}
{self.texts.get('category_text', '')}

{insert_figure('category_chart', 'Performance des différentes catégories de produits face à la satisfaction client.', '0.9')}

\newpage
\section{{Conclusion Générale et Pistes d'Amélioration}}
{self.texts.get('conclusion_text', '')}

\end{{document}}
"""
        return latex

    def render_and_compile(self, filename="rapport_final"):
        tex_path = os.path.join(self.output_dir, f"{filename}.tex")
        with open(tex_path, "w", encoding="utf-8") as f:
            f.write(self.build_latex_content())

        print(f"📝 Fichier LaTeX généré : {tex_path}")

        try:
            print("⚙️ Compilation LaTeX (Passage 1/2 pour la mise en page)...")
            subprocess.run(
                [
                    "pdflatex",
                    "-interaction=nonstopmode",
                    f"-output-directory={self.output_dir}",
                    tex_path,
                ],
                check=True,
                stdout=subprocess.DEVNULL,
            )

            print("⚙️ Compilation LaTeX (Passage 2/2 pour la table des matières)...")
            subprocess.run(
                [
                    "pdflatex",
                    "-interaction=nonstopmode",
                    f"-output-directory={self.output_dir}",
                    tex_path,
                ],
                check=True,
                stdout=subprocess.DEVNULL,
            )

            print(
                f"✅ Rapport PDF finalisé avec succès : {self.output_dir}/{filename}.pdf"
            )
        except subprocess.CalledProcessError:
            print(
                "❌ Erreur de compilation LaTeX. Lisez le fichier output/rapport_final.log pour voir la ligne en erreur."
            )
