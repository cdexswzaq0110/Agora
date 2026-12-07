"""Stock levels: reserve() on order, release() gives it back."""
LEVELS = {"tea": 10, "cup": 5}


def reserve(sku, qty):
    if LEVELS[sku] < qty:
        raise ValueError("out of stock")
    LEVELS[sku] -= qty


def release(sku, qty):
    LEVELS[sku] += qty
