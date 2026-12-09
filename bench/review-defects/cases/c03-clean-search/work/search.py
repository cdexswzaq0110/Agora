def search(items, q):
    """回傳包含 q 的項目（不分大小寫）。"""
    if not q:
        return []
    q = q.lower()
    return [it for it in items if q in it.lower()]
