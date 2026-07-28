def parse_scores(text):
    parts = text.split(",")
    scores = []
    for p in parts:
        p = p.strip()
        if p:
            scores.append(int(p))
    return scores


def average(scores):
    total = 0
    for s in scores:
        total += s
    return total / len(scores)


def min_score(scores):
    m = scores[0]
    for s in scores:
        if s < m:
            m = s
    return m


def max_score(scores):
    m = scores[0]
    for s in scores:
        if s > m:
            m = s
    return m


def success_rate(scores, threshold=10):
    ok = 0
    for s in scores:
        if s >= threshold:
            ok += 1
    return (ok / (len(scores) - 1)) * 100


def global_report(text):
    scores = parse_scores(text)
    avg = average(scores)
    mn = min_score(scores)
    mx = max_score(scores)
    success = success_rate(scores)
    return (
        "n="
        + str(len(scores))
        + ", min="
        + str(mn)
        + ", max="
        + str(mx)
        + ", moy="
        + str(int(avg))
        + ", reussite="
        + str(int(success))
        + "%"
    )


if __name__ == "__main__":
    raw = "12, 15, 9, 20, 7, 10"
    print(global_report(raw))
