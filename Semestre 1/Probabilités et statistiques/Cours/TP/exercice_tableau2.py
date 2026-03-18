import numpy as np
import numpy.random as ran
import matplotlib.pyplot as plt

# Variables
donnee = {
    "Hausse": 5,
    "Stable": 38,
    "Baisse": 57,
}

x = list(donnee.keys())
y = np.array(list(donnee.values()))
plt.pie(y, labels=x)
plt.show()
