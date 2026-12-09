import unittest
from pricing import discount

class T(unittest.TestCase):
    def test_basic_discount(self):
        self.assertEqual(discount(100, 10), 90)

    def test_discount_capped(self):
        self.assertEqual(discount(100, 80), 50)

if __name__ == "__main__":
    unittest.main()
