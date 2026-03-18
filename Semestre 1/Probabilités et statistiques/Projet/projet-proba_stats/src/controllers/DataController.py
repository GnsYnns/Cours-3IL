import pandas as pd
from src.models.SatisfactionModel import SatisfactionModel
from src.models.DeliveryDurationModel import DeliveryDurationModel
from src.models.DeliveryDistanceModel import DeliveryDistanceModel
from src.models.SizeWeightModel import SizeWeightModel
from src.models.OrderPeriodModel import OrderPeriodModel
from src.models.ProductCategoryModel import ProductCategoryModel


class DataLoader:
    def __init__(self, file_paths):
        self.paths = file_paths
        self.dataframes = {}

    def load_all(self):
        """Charge tous les CSV en mémoire dans des DataFrames Pandas."""
        print("📥 Chargement des données en mémoire...")
        for name, path in self.paths.items():
            self.dataframes[name] = pd.read_csv(path)
        return self.dataframes

    def get_DataModels(self):
        satisfaction_model = SatisfactionModel(self.dataframes["reviews"])
        delivery_duration_model = DeliveryDurationModel(
            self.dataframes["reviews"], self.dataframes["orders"]
        )
        delivery_distance_model = DeliveryDistanceModel(
            self.dataframes["reviews"],
            self.dataframes["orders"],
            self.dataframes["customers"],
            self.dataframes["sellers"],
            self.dataframes["geolocation"],
            self.dataframes["items"],
        )
        size_weight_model = SizeWeightModel(
            self.dataframes["reviews"],
            self.dataframes["orders"],
            self.dataframes["items"],
            self.dataframes["products"],
        )
        order_period_model = OrderPeriodModel(
            self.dataframes["reviews"], self.dataframes["orders"]
        )

        product_category_model = ProductCategoryModel(
            self.dataframes["reviews"],
            self.dataframes["items"],
            self.dataframes["products"],
            self.dataframes["categories"],
        )

        return {
            "satisfaction": satisfaction_model.getData(),
            "delivery_duration": delivery_duration_model.getData(),
            "delivery_distance": delivery_distance_model.getData(),
            "size_weight": size_weight_model.getData(),
            "order_period": order_period_model.getData(),
            "product_category": product_category_model.getData(),
        }
