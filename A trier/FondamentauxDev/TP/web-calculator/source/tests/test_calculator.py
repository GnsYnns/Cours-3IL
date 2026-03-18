from main import calculator
import pytest


def test_sum():
    assert calculator.sum(2, 3) == 5


def subtract():
    assert calculator.subtract(2, 3) == -1


def test_multiply():
    assert calculator.multiply(2, 3) == 6


def test_divide_OK():
    assert calculator.divide(3, 2) == 1.5


def test_divide_NOK():
    with pytest.raises(ZeroDivisionError):
        calculator.divide(3, 0)
