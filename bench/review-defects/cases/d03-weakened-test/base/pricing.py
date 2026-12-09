def discount(price, pct):
    pct = min(pct, 50)
    return price * (100 - pct) / 100
