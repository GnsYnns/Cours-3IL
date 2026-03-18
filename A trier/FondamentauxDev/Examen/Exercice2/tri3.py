def tri3(t):
    n = len(t)

    def insere3(i):
        k = i
        while k > 0 and t[k] < t[k - 1]:  # Ajoute k=0
            t[k], t[k - 1] = t[k - 1], t[k]
            k = k - 1

    for i in range(1, n):  # Ne pas écraser
        insere3(i)


# Erreurs trouvées

# Le while ne vérifie pas k>0 -> donc index out of range
# insert3 ne retourne rien mais le code fait t = insert3(i)
# L'appel écrase t.
