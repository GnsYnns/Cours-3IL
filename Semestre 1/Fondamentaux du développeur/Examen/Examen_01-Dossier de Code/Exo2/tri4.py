def tri4(t):
    n = len(t)
    i = 0
    while i < n:
        k = i
        while k > 0 or t[k] < t[k - 1]:
            temp = t[k]
            t[k] = t[k - 1]
            t[k - 1] = temp
        i = i + 1
