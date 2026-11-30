def paginate(items, page, size):
    """Return the items on one page (pages start at 1)."""
    if page < 1 or size < 1:
        raise ValueError("page and size must be >= 1")
    items = list(items)
    start = (page - 1) * size
    return items[start:start + size]
