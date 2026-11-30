import csv


def export_csv(rows, path):
    if not rows:
        raise ValueError("no rows")
    fields = []
    for row in rows:
        for k in row:
            if k not in fields:
                fields.append(k)
    with open(path, "w", encoding="utf-8", newline="") as f:
        w = csv.writer(f)
        w.writerow(fields)
        for row in rows:
            w.writerow(["" if row.get(k) is None else str(row.get(k)) for k in fields])
    return len(rows)
