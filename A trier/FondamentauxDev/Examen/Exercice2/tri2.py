def insere2(t, k):
    # Correction : conditions d'arrêt
    if k == 0 or t[k] >= t[k - 1]:
        return
    t[k], t[k - 1] = t[k - 1], t[k]
    insere2(t, k - 1)


def tri2(t, i=0):
    if i == len(t):  # Fin de tri
        return
    insere2(t, i)
    tri2(t, i + 1)


# Erreurs trouvées

# La récursion ne s’arrête jamais : manque une condition de base.
# tri2 s'appelle récursivement sans fin.
# insere2 ne gère pas le cas k == 0.
