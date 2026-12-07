"""Orders, stored in data/orders.json."""
import json
from datetime import datetime
from pathlib import Path

import config
import stock

DATA = Path("data/orders.json")
STATUSES = ("pending_payment", "paid", "shipped", "cancelled")


def load():
    return json.loads(DATA.read_text(encoding="utf-8"))


def save(orders):
    DATA.write_text(json.dumps(orders, ensure_ascii=False, indent=2), encoding="utf-8")


def create(order_id, email, items):
    """New orders reserve stock immediately and wait for payment."""
    for sku, qty in items.items():
        stock.reserve(sku, qty)
    order = {"id": order_id, "email": email, "items": items, "status": "pending_payment",
             "created_at": datetime.now(config.TIMEZONE).isoformat()}
    save(load() + [order])
    return order
