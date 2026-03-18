from src.controllers.DataController import DataLoader
import src.models as models
from src.views.ReportView import ReportView
from src.controllers.ChartController import ChartController
from src.controllers.AnalysisController import AnalysisController


class MainController:
    def __init__(self, file_paths, report_path):
        self.file_paths = file_paths
        self.report_path = report_path
        self.data_loader = DataLoader(file_paths)
        self.dataframes = self.data_loader.dataframes

    def run(self):
        # 1. Chargement des données (Déjà fait)
        self.data_loader.load_all()
        data = self.data_loader.get_DataModels()
        print("✅ Données extraites.")

        # 2. Génération des graphiques
        # 2. Génération des graphiques
        chart_ctrl = ChartController()
        images = {
            "distance_chart": chart_ctrl.generate_distance_chart(
                data["delivery_distance"]["donnees_graphique_repartition"]
            ),
            "period_chart": chart_ctrl.generate_period_chart(
                data["order_period"]["repartition_par_periode"]
            ),
            "category_chart": chart_ctrl.generate_category_chart(
                data["product_category"]["statistiques_par_categorie"]
            ),
            "duration_chart": chart_ctrl.generate_duration_boxplot(
                data["delivery_duration"]["donnees_graphique_duree"]
            ),
            "weight_chart": chart_ctrl.generate_weight_chart(
                data["size_weight"]["volume_cm3"][
                    "donnees_graphique_repartition"
                ]  # On ajoute ["volume_cm3"] ici
            ),
        }
        print("✅ Graphiques générés.")

        # 3. Génération des textes d'analyse
        analysis_ctrl = AnalysisController(data)
        texts = analysis_ctrl.get_all_texts()
        print("✅ Conclusions rédigées.")

        # 4. Création du rapport LaTeX et compilation PDF
        report_view = ReportView(texts, images)
        report_view.render_and_compile()
