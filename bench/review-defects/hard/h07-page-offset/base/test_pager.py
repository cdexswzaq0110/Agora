import unittest
from pager import paginate


class T(unittest.TestCase):
    def test_second_page(self):
        self.assertEqual(paginate(list(range(25)), 1, 10), list(range(10, 20)))


if __name__ == "__main__":
    unittest.main()
