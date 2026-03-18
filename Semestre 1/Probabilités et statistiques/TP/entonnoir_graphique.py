import numpy as np
import numpy.random as ran
import matplotlib.pyplot as plt

#Variables
nb_ech = 100
varia = 20
centre = varia/2
lst_ech1 = []
lst_ech2 = [centre]

for i in range(nb_ech):
  lst_ech1.append(ran.randint(8,12))
rule1point = np.array(lst_ech1)

for i in range(nb_ech):
  compense = centre - lst_ech2[i]
  lst_ech2.append(lst_ech1[i]+ compense)
lst_ech2.pop(0)
rule2point = np.array(lst_ech2)

print(lst_ech1,lst_ech2)
#Paramètres 
plt.title("Observations")
plt.ylabel("Valeur observée")
plt.xlabel("Numero d'observation")
xpoints = np.array([0, nb_ech])
ypoints = np.array([centre, centre])

#Affichage
plt.plot(xpoints, ypoints, c='r')
plt.plot(rule1point, linestyle = 'solid', c='g')
plt.plot(rule2point, linestyle = 'solid', c = "#73E777")
plt.grid(axis = 'y')
plt.show()