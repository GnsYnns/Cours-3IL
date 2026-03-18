import json


def input_choice(prompt, choices):
    value = None
    prompt += "(" + "/".join(choices) + ") "
    while value not in choices:
        if value is not None:
            print("Valeur invalide")
        value = input(prompt)
    return value


def input_int(prompt):
    while True:
        try:
            return int(input(prompt))
        except ValueError:
            print("Nombre invalide")


with open("data.json") as f:
    data = json.load(f)
    attacks = data["attacks"]
    monsters = data["monsters"]


def input_player():
    name = input_choice("Monstre: ", monsters)
    monster = monsters[name]
    pv = input_int("PV du monstre: ")
    return {"monster": monster, "pv": pv}


def input_attack(player):
    monster = player["monster"]
    name = input_choice(f"Attaque de {monster['name']}: ", monster["attacks"])
    return attacks[name]


def apply_attack(attacker, target, attack):
    print(
        attacker["monster"]["name"],
        "utilise",
        attack["name"],
        ":",
        target["monster"]["name"],
        "perd",
        attack["damage"],
        "PV",
    )
    target["pv"] -= attack["damage"]


if __name__ == "__main__":
    player1 = input_player()
    player2 = input_player()
    print(player1["monster"]["name"], "vs", player2["monster"]["name"])

    while player1["pv"] and player2["pv"] > 0:
        print(player1["monster"]["name"], player1["pv"], "PV")
        print(player2["monster"]["name"], player2["pv"], "PV")

        attack = input_attack(player1)
        apply_attack(player1, player2, attack)

        if player2["pv"] > 0:
            attack = input_attack(player2)
            apply_attack(player1, player2, attack)

    if player1["pv"] > 0:
        print(player1["monster"]["name"], "gagne")
    else:
        print(player2["monster"]["name"], "gagne")
