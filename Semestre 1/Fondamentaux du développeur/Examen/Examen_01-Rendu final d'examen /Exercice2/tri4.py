def tri4(t):
    n = len(t)
    i = 1
    while i < n:
        k = i
        while k > 0 and t[k] < t[k - 1]:  # Remplacement de OR par AND
            t[k], t[k - 1] = t[k - 1], t[k]  # On remonte vers la gauche
            k -= 1
        i += 1  # Incrémentation en dehors de la boucle while


# Erreurs trouvées

# Condition du while est fausse
# Le compteur i est placé au mauvais endroit donc boucle infini
# Le k ne se décrémente jamais
t = [1, 5, 6, 9, 7, 8, 6, 6, 4, 2, 4]
tri4(t)
print(t)
