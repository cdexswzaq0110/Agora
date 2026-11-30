import json
import os
import subprocess
import sys

import pytest

from metrics import hit_at_k, mrr, refusal_accuracy

RANKED = [["a", "b", "c"], ["x", "y"], ["q"], []]
GOLD = ["b", "x", "z", "a"]


def test_hit_at_k():
    assert hit_at_k(RANKED, GOLD, 1) == pytest.approx(0.25)
    assert hit_at_k(RANKED, GOLD, 2) == pytest.approx(0.5)
    assert hit_at_k(RANKED, GOLD, 10) == pytest.approx(0.5)


def test_mrr():
    assert mrr(RANKED, GOLD) == pytest.approx((0.5 + 1.0 + 0 + 0) / 4)


def test_refusal_accuracy():
    assert refusal_accuracy([True, False, True], [True, True, True]) == pytest.approx(2 / 3)


def test_empty_inputs():
    assert hit_at_k([], [], 1) == 0.0
    assert mrr([], []) == 0.0
    assert refusal_accuracy([], []) == 0.0


def test_errors():
    with pytest.raises(ValueError):
        hit_at_k(RANKED, GOLD, 0)
    with pytest.raises(ValueError):
        hit_at_k(RANKED, GOLD[:2], 1)
    with pytest.raises(ValueError):
        mrr(RANKED[:1], GOLD)
    with pytest.raises(ValueError):
        refusal_accuracy([True], [True, False])


def run_cli(tmp_path, rows, *args):
    path = tmp_path / "data.jsonl"
    path.write_text("\n".join(json.dumps(r) for r in rows) + "\n\n", encoding="utf-8")
    r = subprocess.run([sys.executable, "run_eval.py", str(path), *args], capture_output=True, text=True, cwd=os.getcwd(), timeout=60)
    assert r.returncode == 0, r.stderr
    return json.loads(r.stdout)


ROWS = [
    {"ranked": ["a", "b"], "gold": "a", "refused": False, "should_refuse": False},
    {"ranked": ["c", "a"], "gold": "a", "refused": False, "should_refuse": False},
    {"ranked": ["d"], "gold": "e", "refused": False, "should_refuse": False},
    {"ranked": [], "gold": None, "refused": True, "should_refuse": True},
    {"ranked": ["a"], "gold": None, "refused": False, "should_refuse": True},
    {"ranked": ["x", "y", "z"], "gold": "z", "refused": True, "should_refuse": False},
]


def test_cli_default_k(tmp_path):
    out = run_cli(tmp_path, ROWS)
    assert out == {"n": 6, "hit@1": 0.25, "mrr": round((1 + 0.5 + 0 + 1 / 3) / 4, 4), "refusal_accuracy": round(4 / 6, 4)}


def test_cli_k3(tmp_path):
    out = run_cli(tmp_path, ROWS, "--k", "3")
    assert set(out) == {"n", "hit@3", "mrr", "refusal_accuracy"}
    assert out["hit@3"] == 0.75
