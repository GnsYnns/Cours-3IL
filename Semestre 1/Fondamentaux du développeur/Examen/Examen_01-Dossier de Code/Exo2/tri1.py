def tri1(t):
    n = len(t)
    for i in range(n):
        for k in range(i, 1, -1):
            if t[k] < t[k - 1]:
                t[k] = t[k - 1]
                t[k - 1] = t[k]
