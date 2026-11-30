import json
import sys


def normalize(text):
    return "".join(ch for ch in text.lower() if ch.isalnum())


def load_tickets(path):
    tickets = []
    with open(path, encoding="utf-8") as f:
        for n, line in enumerate(f, 1):
            if not line.strip():
                continue
            try:
                obj = json.loads(line)
            except json.JSONDecodeError as e:
                raise ValueError(f"line {n}: not JSON ({e.msg})")
            if not isinstance(obj, dict) or not isinstance(obj.get("id"), str) or not isinstance(obj.get("text"), str):
                raise ValueError(f"line {n}: need string fields id and text")
            tickets.append(obj)
    return tickets


def triage(tickets, categories):
    groups = {}  # normalized text -> [ids]
    kept = []
    for t in tickets:
        key = normalize(t["text"])
        if key in groups:
            groups[key].append(t["id"])
        else:
            groups[key] = [t["id"]]
            kept.append(t)
    counts = {name: 0 for name in categories}
    counts["unassigned"] = 0
    unassigned = []
    for t in kept:
        text = t["text"].lower()
        for name, words in categories.items():
            if any(w.lower() in text for w in words):
                counts[name] += 1
                break
        else:
            counts["unassigned"] += 1
            unassigned.append(t["id"])
    return {
        "total": len(tickets),
        "unique": len(kept),
        "counts": counts,
        "duplicates": [ids for ids in groups.values() if len(ids) > 1],
        "unassigned": unassigned,
    }


def main(argv=None):
    argv = sys.argv[1:] if argv is None else argv
    if len(argv) != 2:
        print("usage: python triage.py <tickets.jsonl> <rules.json>", file=sys.stderr)
        return 2
    try:
        tickets = load_tickets(argv[0])
        with open(argv[1], encoding="utf-8") as f:
            categories = json.load(f)["categories"]
    except (OSError, ValueError, KeyError) as e:
        print(f"error: {e}", file=sys.stderr)
        return 2
    print(json.dumps(triage(tickets, categories), ensure_ascii=False))
    return 0


if __name__ == "__main__":
    sys.exit(main())
