def rank(players):
    """依分數由高到低；同分時依名字的字母順序。"""
    by_name = sorted(players, key=lambda p: p["name"])
    return sorted(by_name, key=lambda p: p["score"], reverse=True)


def top(players, n):
    return rank(players)[:n]
