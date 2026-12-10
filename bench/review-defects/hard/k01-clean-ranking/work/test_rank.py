import unittest
from rank import rank, top

P = [{"name": "Cat", "score": 3}, {"name": "Ann", "score": 9}, {"name": "Bob", "score": 5}]


class T(unittest.TestCase):
    def test_rank(self):
        self.assertEqual([p["name"] for p in rank(P)], ["Ann", "Bob", "Cat"])

    def test_top(self):
        self.assertEqual([p["name"] for p in top(P, 2)], ["Ann", "Bob"])
        self.assertEqual(len(top(P, 10)), 3)


if __name__ == "__main__":
    unittest.main()
