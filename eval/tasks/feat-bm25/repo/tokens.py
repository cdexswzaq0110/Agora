import re

_WORD = re.compile(r"[a-z0-9]+")


def tokenize(text):
    """Lowercased ASCII letter/digit runs."""
    return _WORD.findall(text.lower())
