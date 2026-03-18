from selenium import webdriver
from selenium.webdriver.common.by import By


class AppDriver:
    def __init__(
        self, url: str, remote_driver_host: str, remote_driver_port: int = 4444
    ):
        self.driver = webdriver.Remote(
            command_executor="http://{host}:{port}/wd/hub".format(
                host=remote_driver_host, port=remote_driver_port
            ),
            options=webdriver.FirefoxOptions(),
        )

        self.driver.get(url)

    def close(self):
        self.driver.quit()

    def _find_submit_with_label(self, label: str):
        return next(
            filter(
                lambda input: input.get_attribute("value") == label,
                self.driver.find_elements(By.TAG_NAME, "input"),
            )
        )

    def _type_inputs(self, x: float, y: float):
        firstNumberInput = self.driver.find_element(By.ID, "firstNumber")
        secondNumberInput = self.driver.find_element(By.ID, "secondNumber")
        firstNumberInput.clear()
        secondNumberInput.clear()
        firstNumberInput.send_keys(str(x))
        secondNumberInput.send_keys(str(y))

    def sum(self, x: float, y: float) -> float:
        self._type_inputs(x, y)
        self._find_submit_with_label("Sum").click()

    def multiply(self, x: float, y: float) -> float:
        self._type_inputs(x, y)
        self._find_submit_with_label("Multiplication").click()

    def subtract(self, x: float, y: float) -> float:
        self._type_inputs(x, y)
        self._find_submit_with_label("Subtraction").click()

    def divide(self, x: float, y: float) -> float:
        self._type_inputs(x, y)
        self._find_submit_with_label("Division").click()

    def get_result(self) -> str:
        return self.driver.find_element(By.CSS_SELECTOR, "span.rawNumbers").text
