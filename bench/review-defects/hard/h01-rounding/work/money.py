TAX_RATE = 0.05


def to_dollars(amount):
    """把金額四捨五入到整數元。"""
    return int(round(amount))


def tax_of(amount):
    """營業稅 5%，四捨五入到整數元。"""
    return to_dollars(amount * TAX_RATE)
