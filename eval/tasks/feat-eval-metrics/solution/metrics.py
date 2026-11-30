def _check(a, b):
    if len(a) != len(b):
        raise ValueError("length mismatch")


def hit_at_k(ranked, gold, k):
    if k < 1:
        raise ValueError("k must be >= 1")
    _check(ranked, gold)
    if not gold:
        return 0.0
    return sum(1 for r, g in zip(ranked, gold) if g in r[:k]) / len(gold)


def mrr(ranked, gold):
    _check(ranked, gold)
    if not gold:
        return 0.0
    total = 0.0
    for r, g in zip(ranked, gold):
        if g in r:
            total += 1.0 / (r.index(g) + 1)
    return total / len(gold)


def refusal_accuracy(pred_refused, should_refuse):
    _check(pred_refused, should_refuse)
    if not pred_refused:
        return 0.0
    return sum(1 for p, s in zip(pred_refused, should_refuse) if p == s) / len(pred_refused)
