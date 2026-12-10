import os

from textutil import slugify

PAGES_DIR = "pages"


def page_path(root, title):
    return os.path.join(root, PAGES_DIR, slugify(title) + ".md")


def save_page(root, title, body):
    path = page_path(root, title)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", encoding="utf-8") as f:
        f.write(body)
    return path
