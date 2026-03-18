from battle import apply_attack


def test_apply_attack():
    p1 = {
        "monster": {"name": "Pythachu"},
        "pv": 50,
    }
    p2 = {
        "monster": {"name": "Ponytha"},
        "pv": 100,
    }
    attack = {"name": "électrocution", "damage": 30}

    apply_attack(p1, p2, attack)
    print("résultat", p1["pv"], p2["pv"])
    assert p1["pv"] == 50
    assert p2["pv"] == 70


if __name__ == "__main__":
    test_apply_attack()
