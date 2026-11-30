import re

_RUN = re.compile(r"[A-Za-z0-9]+|[一-鿿]+")


def tokenize(text):
    """ASCII letter/digit runs (lowercased) and CJK character bigrams, in order."""
    out = []
    for run in _RUN.findall(text):
        if "一" <= run[0] <= "鿿":
            if len(run) == 1:
                out.append(run)
            else:
                out.extend(run[i:i + 2] for i in range(len(run) - 1))
        else:
            out.append(run.lower())
    return out
