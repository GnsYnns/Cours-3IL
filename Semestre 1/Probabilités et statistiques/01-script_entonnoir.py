import numpy # Pour des fonctions utiles telles que mean()
import numpy.random as ran # "It has better statistical properties and performance than the [Mersenne Twister] algorithm.". Cf. https://numpy.org/doc/stable/reference/random/index.html#design
                           # Le module random.py utilise aussi l'algorithme du "Mersenne Twister" comme générateur d'aléas. Cf. https://docs.python.org/3/library/random.html
import matplotlib.pyplot as plt # Pour générer des graphiques configurables

# Initialisation : déclaration des variables de modélisation
sans_ajus = []
avec_ajus = []
dix = [] # Ligne de repère de la moyenne théorique
# Initialisation : premier tirage
tirage = ran.uniform(8, 12)
sans_ajus.append(tirage)
avec_ajus.append(tirage)
dix.append(10)
for i in range(99):
    tirage = ran.uniform(8, 12)
    sans_ajus.append(tirage)
    ecart_lance_precedent = 10 - avec_ajus[i]
    avec_ajus.append(tirage + ecart_lance_precedent) # On compense l'écart de la cible au tirage précédent en déplaçant l'entonnoir d'une distance égale et opposée à cet écart
                                                     # Avec un `- ecart_lance_precedent`, je crois que l'on a plus ou moins la 3e règle de Deming
    dix.append(10)

#print(sans_ajus)
#print(avec_ajus)
x = range(0, 100, 1)

plt.figure("Comparaison effets d'un ajustement ou non") # 1re figure
plt.title("Observations")
plt.xlabel("Numéro d'observation")
plt.ylabel("Valeur observée")
#plt.axis([0, 100, -10, 30])
plt.plot(x, sans_ajus, label="sans ajustement - moyenne : {}".format(numpy.mean(sans_ajus)))
plt.plot(x, dix, "--") # Avec des tirets
plt.plot(x, avec_ajus, label="avec ajustement - moyenne : {}".format(numpy.mean(avec_ajus)))
plt.legend() # Nécessaire pour l'affichage des légendes
#plt.show()

# Bonus : courbe avec ajustement utile (de la diapo n° 23)
sans_ajus = []
dix = [] # Ligne de repère de la moyenne théorique
for _ in range(50): # Les 50 premiers tirages se déroulent sans aléa
    tirage = ran.uniform(8, 12)
    sans_ajus.append(tirage)
    dix.append(10)
for _ in range(50): # Après le 50e tirage, on décale l'entonnoir ou la cible de 2 unités
    tirage = ran.uniform(8, 12) + 2
    sans_ajus.append(tirage)
    dix.append(10)

avec_ajus = sans_ajus[57:] # On s'en rend compte au 57 tirage et l'on compense cet aléa
for i in range(len(avec_ajus)):
    avec_ajus[i] = avec_ajus[i] - 2

plt.figure("Exemple d'un ajustement utile") # 2e figure
plt.title("Observations")
plt.xlabel("Numéro d'observation")
plt.ylabel("Valeur observée")
#plt.axis([0, 100, -10, 30])
plt.plot(x, sans_ajus, label="sans ajustement")
plt.plot(x, dix, "--") # Avec des tirets
plt.plot(x[57:], avec_ajus, label="avec ajustement") # Voir aussi https://stackoverflow.com/a/51726722/7009806
plt.legend() # Nécessaire pour l'affichage des légendes

plt.show() # On demande à afficher les différentes figures en même temps