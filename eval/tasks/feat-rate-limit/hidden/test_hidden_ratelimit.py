import pytest

from ratelimit import TokenBucket


class Clock:
    def __init__(self):
        self.now = 50.0

    def __call__(self):
        return self.now


def test_starts_full_and_drains():
    b = TokenBucket(rate=1, capacity=3, clock=Clock())
    assert [b.allow() for _ in range(4)] == [True, True, True, False]


def test_refill_over_time_is_capped():
    clk = Clock()
    b = TokenBucket(rate=2, capacity=4, clock=clk)
    for _ in range(4):
        assert b.allow()
    assert b.tokens == pytest.approx(0)
    clk.now += 0.5
    assert b.tokens == pytest.approx(1)
    clk.now += 100
    assert b.tokens == pytest.approx(4)


def test_fractional_refill():
    clk = Clock()
    b = TokenBucket(rate=0.5, capacity=1, clock=clk)
    assert b.allow()
    clk.now += 1
    assert not b.allow()
    clk.now += 1
    assert b.allow()


def test_denied_request_does_not_consume():
    clk = Clock()
    b = TokenBucket(rate=1, capacity=5, clock=clk)
    assert b.allow(4)
    assert not b.allow(3)
    assert b.tokens == pytest.approx(1)
    clk.now += 2
    assert b.allow(3)
    assert b.tokens == pytest.approx(0)


@pytest.mark.parametrize("rate,capacity", [(0, 5), (-1, 5), (1, 0)])
def test_invalid_construction(rate, capacity):
    with pytest.raises(ValueError):
        TokenBucket(rate, capacity, clock=Clock())


@pytest.mark.parametrize("cost", [0, -1, 6])
def test_invalid_cost(cost):
    b = TokenBucket(1, 5, clock=Clock())
    with pytest.raises(ValueError):
        b.allow(cost)
