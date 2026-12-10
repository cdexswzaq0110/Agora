import unittest
from invoice import Invoice


class T(unittest.TestCase):
    def test_subtotal(self):
        inv = Invoice()
        inv.add("筆", 10, 3)
        inv.add("本子", 25, 2)
        self.assertEqual(inv.subtotal(), 80)


if __name__ == "__main__":
    unittest.main()
