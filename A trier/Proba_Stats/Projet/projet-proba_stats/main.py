from src.controllers.MainController import MainController


def main():
    # Chemins vers les extractions CSV de tes tables
    DATA_PATHS = {
        "reviews": "data/olist_order_reviews_dataset.csv",
        "orders": "data/olist_orders_dataset.csv",
        "customers": "data/olist_customers_dataset.csv",
        "geolocation": "data/olist_geolocation_dataset.csv",
        "items": "data/olist_order_items_dataset.csv",
        "payments": "data/olist_order_payments_dataset.csv",
        "products": "data/olist_products_dataset.csv",
        "sellers": "data/olist_sellers_dataset.csv",
        "categories": "data/product_category_name_translation.csv",
    }

    OUTPUT = "output/rapport_satisfaction.pdf"

    app = MainController(DATA_PATHS, OUTPUT)
    app.run()


if __name__ == "__main__":
    main()
