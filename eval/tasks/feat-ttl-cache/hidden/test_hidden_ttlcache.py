import pytest

from ttlcache import TTLCache


class Clock:
    def __init__(self):
        self.now = 1000.0

    def __call__(self):
        return self.now


def test_set_get_and_default():
    c = TTLCache(2, 10, clock=Clock())
    c.set("a", 1)
    assert c.get("a") == 1
    assert c.get("zz") is None
    assert c.get("zz", "d") == "d"
    assert "a" in c and "zz" not in c


def test_expiry_boundary():
    clk = Clock()
    c = TTLCache(5, 10, clock=clk)
    c.set("a", 1)
    clk.now += 9.5
    assert c.get("a") == 1
    clk.now += 0.5
    assert c.get("a") is None
    assert "a" not in c
    assert len(c) == 0


def test_overwrite_restarts_the_timer():
    clk = Clock()
    c = TTLCache(5, 10, clock=clk)
    c.set("a", 1)
    clk.now += 8
    c.set("a", 2)
    clk.now += 8
    assert c.get("a") == 2


def test_len_counts_only_live_items():
    clk = Clock()
    c = TTLCache(5, 10, clock=clk)
    c.set("a", 1)
    clk.now += 5
    c.set("b", 2)
    assert len(c) == 2
    clk.now += 5
    assert len(c) == 1


def test_lru_eviction_uses_recency_of_get():
    c = TTLCache(2, 100, clock=Clock())
    c.set("a", 1)
    c.set("b", 2)
    assert c.get("a") == 1
    c.set("c", 3)
    assert "b" not in c
    assert c.get("a") == 1 and c.get("c") == 3


def test_set_existing_key_counts_as_use():
    c = TTLCache(2, 100, clock=Clock())
    c.set("a", 1)
    c.set("b", 2)
    c.set("a", 10)
    c.set("c", 3)
    assert c.get("a") == 10 and "b" not in c


def test_expired_items_are_dropped_before_lru():
    clk = Clock()
    c = TTLCache(2, 10, clock=clk)
    c.set("old", 1)
    clk.now += 5
    c.set("fresh", 2)
    clk.now += 6  # "old" expired, "fresh" alive
    c.get("fresh")
    c.set("new", 3)
    assert c.get("fresh") == 2 and c.get("new") == 3
    assert len(c) == 2


@pytest.mark.parametrize("maxsize,ttl", [(0, 10), (-1, 10), (2, 0), (2, -5)])
def test_invalid_arguments(maxsize, ttl):
    with pytest.raises(ValueError):
        TTLCache(maxsize, ttl, clock=Clock())
