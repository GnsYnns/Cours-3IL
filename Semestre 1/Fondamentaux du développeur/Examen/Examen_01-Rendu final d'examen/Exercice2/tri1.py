def tri1(t):
    n = len(t)
    for i in range(1, n):  # Correction : on commence à 1
        for k in range(i, 0, -1):  # On va jusqu'à 1 inclus
            if t[k] < t[k - 1]:
                # Correction : échange correct
                t[k], t[k - 1] = t[k - 1], t[k]
            else:
                break  # Correction : arrêt si la place est trouvée


# Erreurs trouvées

# La boucle for k in range(i, 1, -1) est fausse : elle ne s’arrête pas au bon moment.
# L’échange utilise deux fois t[k], ce qui écrase une valeur.
# Absence de condition d’arrêt correcte.
