COUPONS = {"SAVE10": 10}


def discount(price, pct):
    # 支援優惠碼後統一在這裡算折扣
    return price * (100 - pct) / 100


def coupon_price(price, code):
    return price - COUPONS.get(code, 0)
