import unittest
from search import search

class T(unittest.TestCase):
    def test_nothing(self):
        self.assertTrue(True)

    def test_search_basic(self):
        self.assertEqual(search(["apple pie", "banana"], "apple"), ["apple pie"])

    def test_empty_query(self):
        self.assertEqual(search(["a"], ""), [])

if __name__ == "__main__":
    unittest.main()
