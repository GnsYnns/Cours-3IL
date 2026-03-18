import numpy as np
import matplotlib.pyplot as plt

# Données
donnee = {
    "Salle 1": [18, 8],
    "Salle 2": [50, 18],
    "Salle 3": [25, 2],
    "Salle 4": [17, 2],
    "Salle 5": [20, 3],
    "Salle 6": [50, 1],
    "Salle 7": [20, 7],
}

salles = list(donnee.keys())
val1 = [donnee[s][0] for s in salles]
val2 = [donnee[s][1] for s in salles]

x = np.arange(len(salles))
largeur = 0.35

# Graphique
fig, ax = plt.subplots(figsize=(10, 5))

ax.bar(x - largeur / 2, val1, largeur, label="juillet 1985")
ax.bar(x + largeur / 2, val2, largeur, label="février 1992")

ax.set_xticks(x)
ax.set_xticklabels(salles, rotation=45)
ax.set_ylabel("Bloc opératoire")
ax.set_title("Concentrations de N2O par salle")
ax.legend()

plt.tight_layout()
plt.show()
