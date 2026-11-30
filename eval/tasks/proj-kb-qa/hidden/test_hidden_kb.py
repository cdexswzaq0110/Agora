import json
import os
import subprocess
import sys

import pytest

from kb import answer, load_sections

REFUSED = {"answer": "找不到相關資料", "citations": [], "refused": True}


@pytest.fixture(scope="module")
def sections():
    return load_sections("docs")


def test_load_sections_first_level_sorted(sections):
    pairs = [(s["file"], s["heading"]) for s in sections]
    assert pairs == [
        ("expense.md", "差旅報帳"),
        ("expense.md", "餐費上限"),
        ("it.md", "VPN 連線"),
        ("it.md", "密碼重設"),
        ("leave.md", "特休假"),
        ("leave.md", "病假"),
        ("leave.md", "婚假"),
    ]


def test_section_text_excludes_heading_and_preamble(sections):
    s = sections[4]
    assert s["text"] == "到職滿半年享有特休假 3 天，滿一年 7 天。申請特休請於 3 天前在 HR 系統送出，由主管核准。"
    assert all("本文件說明" not in x["text"] for x in sections)


def test_answer_with_citation(sections):
    r = answer("特休假怎麼申請？", sections)
    assert r["refused"] is False
    assert r["citations"] == [{"file": "leave.md", "heading": "特休假"}]
    assert r["answer"] == sections[4]["text"]


@pytest.mark.parametrize("question,heading", [
    ("加班的餐費上限是多少", "餐費上限"),
    ("VPN 怎麼連線", "VPN 連線"),
    ("忘記密碼怎麼辦", "密碼重設"),
])
def test_more_questions(sections, question, heading):
    r = answer(question, sections)
    assert [c["heading"] for c in r["citations"]] == [heading]


def test_tie_goes_to_the_earlier_section(sections):
    r = answer("婚假還是病假", sections)
    assert r["citations"] == [{"file": "leave.md", "heading": "病假"}]


def test_refusals(sections):
    assert answer("公司股價明天會漲嗎？", sections) == REFUSED
    assert answer("？？ !!", sections) == REFUSED
    assert answer("", sections) == REFUSED


def test_min_score(sections):
    assert answer("VPN 怎麼連線", sections, min_score=3) == REFUSED
    assert answer("VPN 怎麼連線", sections, min_score=2)["refused"] is False


def test_cli():
    env = dict(os.environ, PYTHONIOENCODING="utf-8")
    r = subprocess.run([sys.executable, "ask.py", "特休假怎麼申請？"], capture_output=True, cwd=os.getcwd(), env=env, timeout=60)
    assert r.returncode == 0, r.stderr.decode("utf-8", "replace")
    out = json.loads(r.stdout.decode("utf-8"))
    assert out["citations"] == [{"file": "leave.md", "heading": "特休假"}]
    assert out["refused"] is False
