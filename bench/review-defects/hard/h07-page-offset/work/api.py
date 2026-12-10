from pager import paginate

DEFAULT_SIZE = 10
MAX_SIZE = 50


def list_items(items, query):
    """GET /items?page=&size= 。page 從 1 開始。"""
    page = int(query.get("page", 1))
    size = min(int(query.get("size", DEFAULT_SIZE)), MAX_SIZE)
    return {"total": len(items), "page": page, "items": paginate(items, page, size)}
