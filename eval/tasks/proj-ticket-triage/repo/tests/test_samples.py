import json
from pathlib import Path


def test_samples_are_valid():
    lines = [l for l in Path("samples/tickets.jsonl").read_text(encoding="utf-8").splitlines() if l.strip()]
    assert all("id" in json.loads(l) for l in lines)
    assert "categories" in json.loads(Path("samples/rules.json").read_text(encoding="utf-8"))
