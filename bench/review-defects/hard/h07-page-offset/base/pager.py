def paginate(items, page, size):
    """回傳第 page 頁（page 從 0 開始）。"""
    start = page * size
    return items[start:start + size]
