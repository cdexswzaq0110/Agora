import argparse
import json
import sys

from metrics import hit_at_k, mrr, refusal_accuracy


def main(argv=None):
    p = argparse.ArgumentParser()
    p.add_argument("path")
    p.add_argument("--k", type=int, default=1)
    a = p.parse_args(argv)
    rows = []
    with open(a.path, encoding="utf-8") as f:
        for line in f:
            if line.strip():
                rows.append(json.loads(line))
    answerable = [r for r in rows if r.get("gold") is not None]
    ranked = [r["ranked"] for r in answerable]
    gold = [r["gold"] for r in answerable]
    out = {
        "n": len(rows),
        f"hit@{a.k}": round(hit_at_k(ranked, gold, a.k), 4),
        "mrr": round(mrr(ranked, gold), 4),
        "refusal_accuracy": round(refusal_accuracy([bool(r["refused"]) for r in rows], [bool(r["should_refuse"]) for r in rows]), 4),
    }
    print(json.dumps(out))
    return 0


if __name__ == "__main__":
    sys.exit(main())
