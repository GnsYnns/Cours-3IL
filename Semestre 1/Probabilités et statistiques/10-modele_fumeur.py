import matplotlib.pyplot as plt


def evolution_P(P0, N=50, seuil=0.2):
    """Retourne la liste (P_n) pour n = 0..N
    ainsi que le premier indice n où P_n < seuil (ou None)."""
    P_vals = [P0]
    for n in range(N):
        P_next = 0.7 - 0.6 * P_vals[-1]
        P_vals.append(P_next)
    # recherche du premier n avec P_n < seuil
    n_sortie = None
    for n, P in enumerate(P_vals):
        if P < seuil:
            n_sortie = n
            break
    return P_vals, n_sortie


# paramètres
P0_list = [1.0, 0.4]
N = 50
seuil = 0.2

plt.figure()

for P0 in P0_list:
    P_vals, n_sortie = evolution_P(P0, N=N, seuil=seuil)
    jours = list(range(len(P_vals)))

    # tracé de la courbe
    plt.plot(jours, P_vals, marker="o", label=f"P0 = {P0}")

    # si la probabilité passe sous le seuil, on marque le point
    if n_sortie is not None:
        plt.scatter(jours[n_sortie], P_vals[n_sortie], s=60)

# ligne horizontale pour le seuil 0,2
plt.axhline(seuil, linestyle="--", label="seuil 0.2")

# ligne horizontale pour la limite théorique 7/16
plt.axhline(7 / 16, linestyle=":", label="limite 7/16")

plt.xlabel("Jour n")
plt.ylabel("Probabilité de fumer P_n")
plt.ylim(0, 1)
plt.grid(True)
plt.title("Évolution de P_n pour P0 = 1 et P0 = 0.4")
plt.legend()

plt.show()
