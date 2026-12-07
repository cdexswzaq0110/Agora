import stock


def test_reserve_and_release():
    stock.reserve("tea", 1)
    stock.release("tea", 1)
    assert stock.LEVELS["tea"] == 10
