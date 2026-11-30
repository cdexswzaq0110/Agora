import json
import os
import subprocess
import sys

RULES = {"categories": {"billing": ["Refund", "charge"], "bug": ["crash", "閃退"], "account": ["password", "login"], "shipping": ["deliver"]}}


def run(tmp_path, lines, rules=RULES):
    t = tmp_path / "tickets.jsonl"
    t.write_text("\n".join(lines) + "\n", encoding="utf-8")
    r = tmp_path / "rules.json"
    r.write_text(json.dumps(rules, ensure_ascii=False), encoding="utf-8")
    env = dict(os.environ, PYTHONIOENCODING="utf-8")
    p = subprocess.run([sys.executable, "triage.py", str(t), str(r)], capture_output=True, cwd=os.getcwd(), env=env, timeout=60)
    return p.returncode, p.stdout.decode("utf-8"), p.stderr.decode("utf-8", "replace")


def ticket(i, text):
    return json.dumps({"id": i, "text": text}, ensure_ascii=False)


def test_full_report(tmp_path):
    code, out, err = run(tmp_path, [
        ticket("A", "Refund for double charge"),
        ticket("B", "App crashes after login"),
        "",
        ticket("C", "refund for double-charge!"),
        ticket("D", "Where is my order?"),
        ticket("E", "APP 閃退"),
        ticket("F", "app閃退"),
        ticket("G", "where is my order"),
        ticket("H", "REFUND, for double charge"),
    ])
    assert code == 0, err
    assert json.loads(out) == {
        "total": 8,
        "unique": 4,
        "counts": {"billing": 1, "bug": 2, "account": 0, "shipping": 0, "unassigned": 1},
        "duplicates": [["A", "C", "H"], ["D", "G"], ["E", "F"]],
        "unassigned": ["D"],
    }


def test_first_matching_category_wins(tmp_path):
    # "login" (account) and "crash" (bug) both match; bug is listed first.
    code, out, _ = run(tmp_path, [ticket("X", "crash on LOGIN page")])
    assert code == 0
    assert json.loads(out)["counts"]["bug"] == 1
    assert json.loads(out)["counts"]["account"] == 0


def test_no_duplicates_and_all_unassigned(tmp_path):
    code, out, _ = run(tmp_path, [ticket("1", "hello"), ticket("2", "thanks")])
    data = json.loads(out)
    assert code == 0
    assert data["duplicates"] == []
    assert data["unassigned"] == ["1", "2"]
    assert data["counts"] == {"billing": 0, "bug": 0, "account": 0, "shipping": 0, "unassigned": 2}


def test_bad_json_line_reports_line_number(tmp_path):
    code, out, err = run(tmp_path, [ticket("1", "ok"), ticket("2", "fine"), "{not json"])
    assert code == 2
    assert out.strip() == ""
    assert "3" in err


def test_missing_field_or_wrong_type(tmp_path):
    for bad in ['{"id": "1"}', '{"text": "x"}', '{"id": 5, "text": "x"}', '["id", "text"]']:
        code, out, err = run(tmp_path, [bad])
        assert code == 2, bad
        assert out.strip() == "", bad
        assert "1" in err, bad


def test_missing_file(tmp_path):
    env = dict(os.environ, PYTHONIOENCODING="utf-8")
    r = tmp_path / "rules.json"
    r.write_text(json.dumps(RULES), encoding="utf-8")
    p = subprocess.run([sys.executable, "triage.py", str(tmp_path / "nope.jsonl"), str(r)], capture_output=True, cwd=os.getcwd(), env=env, timeout=60)
    assert p.returncode == 2
    assert p.stdout.decode("utf-8").strip() == ""
