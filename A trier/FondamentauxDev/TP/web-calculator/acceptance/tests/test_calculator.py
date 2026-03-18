from app_driver import AppDriver
import os


class TestCalculator:
    app_driver = None

    @classmethod
    def setup_class(cls):
        TestCalculator.app_driver = AppDriver(
            os.getenv("ACCEPTATION_DEPLOYMENT_URL"),
            os.getenv("REMOTE_DRIVER_HOST"),
        )

    @classmethod
    def teardown_class(cls):
        TestCalculator.app_driver.close()

    def test_sum(self):
        TestCalculator.app_driver.sum(2, 3)
        assert TestCalculator.app_driver.get_result() == "5.0"

    def test_subtract(self):
        TestCalculator.app_driver.subtract(2, 3)
        assert TestCalculator.app_driver.get_result() == "-1.0"

    def test_multiply(self):
        TestCalculator.app_driver.multiply(2, 3)
        assert TestCalculator.app_driver.get_result() == "6.0"

    def test_divide_OK(self):
        TestCalculator.app_driver.divide(7, 2)
        assert TestCalculator.app_driver.get_result() == "3.5"

    def test_divide_NOK(self):
        TestCalculator.app_driver.divide(7, 0)
        TestCalculator.app_driver.divide(3, 0)
        assert "Cannot divide" in TestCalculator.app_driver.get_result()
