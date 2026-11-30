def paginate(items, page, size):
    """Return the items on one page."""
    start = page * size
    return items[start:start + size]
