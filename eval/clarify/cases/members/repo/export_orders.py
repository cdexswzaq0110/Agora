"""Existing export for accounting: `python export_orders.py 2026-01 out.csv`."""
import csv
import sys


def write_csv(rows, header, path):
    # utf-8-sig: the office opens these in Excel.
    with open(path, "w", newline="", encoding="utf-8-sig") as f:
        w = csv.writer(f)
        w.writerow(header)
        w.writerows(rows)


if __name__ == "__main__":
    write_csv([], ["id", "total"], sys.argv[2])
