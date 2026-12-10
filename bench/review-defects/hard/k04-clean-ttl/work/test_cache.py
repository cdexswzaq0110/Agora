import unittest
from cache import TTLCache


class Clock:
    def __init__(self):
        self.now = 0.0

    def __call__(self):
        return self.now


class T(unittest.TestCase):
    def test_fresh(self):
        clock = Clock()
        c = TTLCache(10, clock)
        c.set("k", 1)
        clock.now = 5
        self.assertEqual(c.get("k"), 1)

    def test_expires(self):
        clock = Clock()
        c = TTLCache(10, clock)
        c.set("k", 1)
        clock.now = 1000
        self.assertIsNone(c.get("k"))

    def test_delete(self):
        c = TTLCache(10, Clock())
        c.set("k", 1)
        c.delete("k")
        self.assertIsNone(c.get("k"))


if __name__ == "__main__":
    unittest.main()
