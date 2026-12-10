import json
import os


def load_json(path):
    if not os.path.exists(path):
        return {}
    with open(path, encoding="utf-8") as f:
        return json.load(f)
def save_json(path, data):
    """寫入 JSON；成功回傳 True，失敗回傳 False。"""
    try:
        with open(path, "w", encoding="utf-8") as f:
            json.dump(data, f, ensure_ascii=False)
        return True
    except (OSError, TypeError, ValueError):
        return False
