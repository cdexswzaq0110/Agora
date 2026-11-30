from pathlib import Path


def test_knowledge_base_exists():
    assert sorted(p.name for p in Path("docs").glob("*.md")) == ["expense.md", "it.md", "leave.md"]
