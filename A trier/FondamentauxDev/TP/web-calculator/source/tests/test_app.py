from fastapi.testclient import TestClient
from main.app import app
from fastapi.responses import HTMLResponse
import html2text

client = TestClient(app)


def test_home():
    response: HTMLResponse = client.get("/")
    assert response.status_code == 200
    assert "Calculator" in response.text


def test_add():
    response: HTMLResponse = client.post(
        "/", data={"firstNumber": 2, "secondNumber": 3, "operator": "Sum"}
    )
    assert "Result: 5" in html2text.html2text(response.text)


def test_divide_OK():
    response: HTMLResponse = client.post(
        "/", data={"firstNumber": 5, "secondNumber": 2, "operator": "Division"}
    )
    assert "Result: 2.5" in html2text.html2text(response.text)


def test_divide_NOK():
    response: HTMLResponse = client.post(
        "/", data={"firstNumber": 5, "secondNumber": 0, "operator": "Division"}
    )
    assert "Cannot divide" in html2text.html2text(response.text)
