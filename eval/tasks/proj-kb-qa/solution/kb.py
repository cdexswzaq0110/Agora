import re
from pathlib import Path

_RUN = re.compile(r"[A-Za-z0-9]+|[一-鿿]+")
REFUSAL = "找不到相關資料"


def tokenize(text):
    out = []
    for run in _RUN.findall(text):
        if "一" <= run[0] <= "鿿":
            out.extend([run] if len(run) == 1 else [run[i:i + 2] for i in range(len(run) - 1)])
        else:
            out.append(run.lower())
    return out


def load_sections(docs_dir="docs"):
    sections = []
    for path in sorted(Path(docs_dir).glob("*.md"), key=lambda p: p.name):
        if not path.is_file():
            continue
        current = None
        lines = []
        for line in path.read_text(encoding="utf-8").splitlines():
            if line.startswith("## "):
                if current is not None:
                    sections.append({"file": path.name, "heading": current, "text": "\n".join(lines).strip()})
                current = line[3:].strip()
                lines = []
            elif current is not None:
                lines.append(line)
        if current is not None:
            sections.append({"file": path.name, "heading": current, "text": "\n".join(lines).strip()})
    return sections


def answer(question, sections, min_score=1):
    q = set(tokenize(question))
    best, best_score = None, 0
    if q:
        for s in sections:
            score = len(q & set(tokenize(s["heading"] + "\n" + s["text"])))
            if score > best_score:
                best, best_score = s, score
    if best is None or best_score < min_score:
        return {"answer": REFUSAL, "citations": [], "refused": True}
    return {"answer": best["text"], "citations": [{"file": best["file"], "heading": best["heading"]}], "refused": False}
