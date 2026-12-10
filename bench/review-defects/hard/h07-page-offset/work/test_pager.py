import unittest
from api import list_items
from pager import paginate


class T(unittest.TestCase):
    def test_second_page(self):
        self.assertEqual(paginate(list(range(25)), 1, 10), list(range(10, 20)))

    def test_first_page(self):
        self.assertEqual(paginate(list(range(25)), 0, 10), list(range(10)))

    def test_default_size(self):
        self.assertEqual(len(list_items(list(range(25)), {})["items"]), 10)

    def test_size_capped(self):
        self.assertEqual(len(list_items(list(range(120)), {"size": "100"})["items"]), 50)

    def test_total(self):
        self.assertEqual(list_items(list(range(25)), {})["total"], 25)


if __name__ == "__main__":
    unittest.main()
