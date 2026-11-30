import json
import re

CATEGORIES = ("billing", "bug", "account", "other")
FALLBACK = {"category": "other", "urgency": 2, "reason": "fallback"}
_FENCE = re.compile(r"^```(?:json)?\s*(.*?)\s*```$", re.S)

PROMPT = """Classify this customer support ticket.
Reply with only a JSON object: {{"category": one of {cats}, "urgency": 1, 2 or 3, "reason": short text}}.

Ticket:
{text}"""


def _parse(raw):
    s = raw.strip()
    m = _FENCE.match(s)
    if m:
        s = m.group(1)
    data = json.loads(s)
    if not isinstance(data, dict):
        raise ValueError("not an object")
    cat, urg, reason = data.get("category"), data.get("urgency"), data.get("reason")
    if cat not in CATEGORIES:
        raise ValueError("bad category")
    if type(urg) is not int or urg not in (1, 2, 3):
        raise ValueError("bad urgency")
    if not isinstance(reason, str) or not reason.strip():
        raise ValueError("bad reason")
    return {"category": cat, "urgency": urg, "reason": reason}


def classify(text, backend, max_retries=2):
    prompt = PROMPT.format(cats=", ".join(CATEGORIES), text=text)
    for _ in range(1 + max_retries):
        try:
            return _parse(backend.complete(prompt))
        except (TimeoutError, ValueError):
            continue
    return dict(FALLBACK)
