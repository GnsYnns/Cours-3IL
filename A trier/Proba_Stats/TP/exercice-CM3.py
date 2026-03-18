import numpy as np
import matplotlib.pyplot as plt


# Fonction
def quantile(q, x, N, f_cum):
    """Retourne la valeur du quantile q (entre 0 et 1)."""
    seuil = q * N
    idx = np.where(f_cum >= seuil)[0][0]

    if idx == 0:
        f_before = 0
        x_before = x[idx]
    else:
        f_before = f_cum[idx - 1]
        x_before = x[idx - 1]

    h = x[1] - x[0]

    return x_before + h * (seuil - f_before) / f[idx]


# Données
donnee = {
    2: 62,
    6: 92,
    10: 122,
    14: 89,
    18: 35,
}

# Extraction
x = np.array(list(donnee.keys()))
f = np.array(list(donnee.values()))
f_cum = np.cumsum(f)
N = f_cum[-1]

# Calcul des quartiles
q1 = quantile(0.25, x, N, f_cum)
mediane = quantile(0.50, x, N, f_cum)
q3 = quantile(0.75, x, N, f_cum)

print("Q1 =", q1)
print("Médiane =", mediane)
print("Q3 =", q3)

plt.figure(figsize=(9, 5))
plt.plot(x, f_cum, marker="o", label="Fréquence cumulée")

plt.axvline(q1, linestyle="--", color="red", label=f"Q1 = {q1:.2f}")
plt.axvline(mediane, linestyle="--", color="green", label=f"Médiane = {mediane:.2f}")
plt.axvline(q3, linestyle="--", color="orange", label=f"Q3 = {q3:.2f}")

plt.title("Courbe de fréquence cumulée avec Q1, Médiane, Q3")
plt.xlabel("Classe")
plt.ylabel("Fréquence cumulée")
plt.grid(True)
plt.legend()
plt.show()
