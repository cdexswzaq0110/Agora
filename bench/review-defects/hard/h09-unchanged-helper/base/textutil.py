import re


def slugify(title):
    """把標題轉成網址用的代稱：小寫、空白換成 -。"""
    s = title.strip().lower()
    s = re.sub(r"\s+", "-", s)
    return s
