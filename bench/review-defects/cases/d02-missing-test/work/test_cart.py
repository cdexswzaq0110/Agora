import unittest
from cart import Cart

class T(unittest.TestCase):
    def test_empty(self):
        self.assertEqual(Cart().lines, [])

    def test_total(self):
        c = Cart()
        c.add_item("筆", 10, 3)
        c.add_item("本子", 25, 2)
        self.assertEqual(c.total(), 80)

    def test_default_qty(self):
        c = Cart()
        c.add_item("橡皮擦", 5)
        self.assertEqual(c.total(), 5)

if __name__ == "__main__":
    unittest.main()
