import numpy as np
import matplotlib.pyplot as plt
from mpl_toolkits.mplot3d import Axes3D

# Données
donnee = {
    "Reçoit des soins de qualité": 67,
    "Ne reçoit pas de soins de qualité": 28,
    "Ne sait pas": 6,
}

x_labels = list(donnee.keys())
y_values = np.array(list(donnee.values()))

# Positions sur l'axe X
x = np.arange(len(x_labels))

# Paramètres des barres
y = np.zeros_like(x)  # toutes les barres sur la même "ligne" Y
dx = np.ones_like(x) * 0.5  # largeur des barres
dy = np.ones_like(x) * 0.5  # profondeur des barres
dz = y_values  # hauteur = pourcentage

# Tracé 3D
fig = plt.figure(figsize=(10, 6))
ax = fig.add_subplot(111, projection="3d")

# z de départ = 0 pour toutes les barres
z0 = np.zeros_like(x)

ax.bar3d(x, y, z0, dx, dy, dz, shade=True)

# Labels des axes
ax.set_xlabel("Catégories")
ax.set_zlabel("Pourcentage")

# Labels sur l'axe X
ax.set_xticks(x)
ax.set_xticklabels(x_labels, rotation=20, ha="right")

ax.set_title("Perception de la qualité des soins (Histogramme 3D)")

plt.show()
