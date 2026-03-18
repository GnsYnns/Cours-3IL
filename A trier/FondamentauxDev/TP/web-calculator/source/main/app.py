from fastapi import FastAPI, Request, Form
from fastapi.templating import Jinja2Templates
from fastapi.responses import HTMLResponse
from fastapi.staticfiles import StaticFiles
from typing import Annotated
from main import calculator

app = FastAPI()

app.mount("/static", StaticFiles(directory="static"), name="static")

templates = Jinja2Templates(directory="templates")


@app.get("/", response_class=HTMLResponse)
async def root(request: Request):
    return templates.TemplateResponse(
        "index.html.j2",
        {
            "request": request,
            "firstNumberInput": 0,
            "secondNumberInput": 0,
            "resultPresent": False,
        },
    )


@app.post("/", response_class=HTMLResponse)
async def compute(
    request: Request,
    firstNumber: Annotated[float, Form()],
    secondNumber: Annotated[float, Form()],
    operator: Annotated[str, Form()],
):
    result: str = None
    match operator:
        case "Multiplication":
            result = calculator.multiply(firstNumber, secondNumber)
        case "Subtraction":
            result = calculator.subtract(firstNumber, secondNumber)
        case "Sum":
            result = calculator.sum(firstNumber, secondNumber)
        case "Division":
            try:
                result = calculator.divide(firstNumber, secondNumber)
            except ZeroDivisionError:
                result = "Cannot divide by zero!"

        case _:
            raise Exception("Invalid operator")

    return templates.TemplateResponse(
        "index.html.j2",
        {
            "request": request,
            "firstNumberInput": firstNumber,
            "secondNumberInput": secondNumber,
            "resultOutput": result,
            "resultPresent": True,
        },
    )
