ADMIN_EMAIL = "ops@example.com"


def order_confirmed(order, mailer):
    """寄訂單確認信給客戶；訂單沒有客戶信箱時寄給管理員。"""
    to = order.get("email") or ADMIN_EMAIL
    mailer.send(to, f"訂單 #{order['id']} 已成立", _body(order))


def _body(order):
    lines = [f"{name} x{qty}  {price * qty} 元" for name, price, qty in order["items"]]
    lines.append(f"合計 {order['total']} 元")
    return "\n".join(lines)
