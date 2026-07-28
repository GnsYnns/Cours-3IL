def tri3(t):
    n = len(t)

    def insere3(i):
        k = i
        while t[k] < t[k - 1]:
            temp = t[k]
            t[k] = t[k - 1]
            t[k - 1] = temp
            k = k - 1

    for i in range(n):
        t = insere3(i)
