def place_order(db, customer_email, items):
    """items 是 (品名, 單價, 數量) 的清單。"""
    if not items:
        raise ValueError("訂單沒有品項")
    order_id = len(db) + 1
    db[order_id] = {
        "id": order_id,
        "customer_email": customer_email,
        "items": list(items),
        "total": sum(price * qty for _, price, qty in items),
    }
    return order_id
