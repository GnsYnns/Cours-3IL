import numpy as np
import numpy.random as ran
import matplotlib.pyplot as plt

# Variables
donnee = {
    "Fortement d'accord": 24,
    "Plutôt d'accord": 32,
    "Plutôt en désaccord": 31,
    "Fortement en désaccord": 29,
}

plt.ylabel("Attitude")
plt.xlabel("% des canadiens")
x = np.array(list(donnee.keys()))
y = np.array(list(donnee.values()))
plt.barh(x, y)
plt.show()
