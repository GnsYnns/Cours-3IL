def insere2(t, k):
    if t[k] < t[k - 1]:
        temp = t[k]
        t[k] = t[k - 1]
        t[k - 1] = temp
        insere2(t, k - 1)


def tri2(t, i=0):
    insere2(t, i)
    tri2(t, i + 1)
