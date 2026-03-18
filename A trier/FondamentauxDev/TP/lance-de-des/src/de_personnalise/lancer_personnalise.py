import numpy as np


def lanceDePerso(nbFaces: int) -> int:
    """
    Lance un dé personnalisé

    Args:
        nbFaces (int): nombre de faces du dé

    Returns:
        int: résultat du dé
    """

    return np.random.randint(1, nbFaces)
