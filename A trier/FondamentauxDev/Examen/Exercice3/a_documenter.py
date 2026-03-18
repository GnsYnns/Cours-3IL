def parse_parse_scores_report_list_int(text_raw_str: str) -> list[int]:
    """Fonction qui transforme une liste de score en format string en
    une liste de int

    Args:
        text_raw_str (str): Texte en brut sous format string

    Returns:
        (list[int]): Liste de score sous un format de liste de nombre entier
    """
    parts = text_raw_str.split(",")
    parse_scores_report_list_int = []
    for p in parts:
        p = p.strip()
        if p:
            parse_scores_report_list_int.append(int(p))
    return parse_scores_report_list_int


def average(parse_scores_report_list_int: list[int]) -> float:
    """Fonction qui calcule le score moyen à partir d'un liste de score

    Args:
        parse_scores_report_list_int (list[int]): Liste de score en format liste d'entier

    Returns:
        (float): Renvoie le score moyen en format float
    """
    total_score_int = 0
    for s in parse_scores_report_list_int:
        total_score_int += s
    return total_score_int / len(parse_scores_report_list_int)


def min_score(parse_scores_report_list_int: list[int]) -> int:
    """Fonction qui trouve le score minimum à partir d'un liste de score

    Args:
        parse_scores_report_list_int (list[int]): Liste de score en format liste d'entier

    Returns:
        (int): Renvoie le score minimum en format entier
    """
    minimal_score_int = parse_scores_report_list_int[0]
    for s in parse_scores_report_list_int:
        if s < minimal_score_int:
            minimal_score_int = s
    return minimal_score_int


def max_score(parse_scores_report_list_int: list[int]) -> int:
    """Fonction qui trouve le score maximum à partir d'un liste de score


    Args:
        parse_scores_report_list_int (list[int]): Liste de score en format liste d'entier

    Returns:
        (int): Renvoie le score minimum en format entier
    """
    maximal_score_int = parse_scores_report_list_int[0]
    for score_int in parse_scores_report_list_int:
        if score_int > maximal_score_int:
            maximal_score_int = score_int
    return maximal_score_int


def success_rate_float_rate(
    parse_scores_report_list_int: list[int], threshold=10
) -> int:
    """Fonction qui trouve le nombre de personne ayant eu un score acceptable, le score accepatable est gérer par threshold.

    Args:
        parse_scores_report_list_int (list[int]): Liste de score en format liste d'entier
        threshold (int, optional): Nombre entier qui définit le minimum pour un score acceptable. Defaults to 10.

    Returns:
        _type_: _description_
    """
    success_score_number_int = 0
    for score_int in parse_scores_report_list_int:
        if score_int >= threshold:
            success_score_number_int += 1
    return (success_score_number_int / (len(parse_scores_report_list_int) - 1)) * 100


def global_report(score_report_raw_str: str) -> str:
    """Fonction qui permet de transformer un texte en un texte qui donne des données issus du texte score de départ

    Args:
        score_report_raw_str (str): _description_

    Returns:
        (str): _description_
    """
    parse_scores_report_list_int = parse_parse_scores_report_list_int(
        score_report_raw_str
    )
    average_score_float = average(parse_scores_report_list_int)
    minimum_score_int = min_score(parse_scores_report_list_int)
    maximum_score_int = max_score(parse_scores_report_list_int)
    success_rate_float = success_rate_float_rate(parse_scores_report_list_int)
    return (
        "n="
        + str(len(parse_scores_report_list_int))
        + ", min="
        + str(minimum_score_int)
        + ", max="
        + str(maximum_score_int)
        + ", moy="
        + str(int(average_score_float))
        + ", reussite="
        + str(int(success_rate_float))
        + "%"
    )


if __name__ == "__main__":
    score_report_raw_str = "12, 15, 9, 20, 7, 10"
    print(global_report(score_report_raw_str))
