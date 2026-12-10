import unittest
from invoice import Invoice


class T(unittest.TestCase):
    def test_subtotal(self):
        inv = Invoice()
        inv.add("筆", 10, 3)
        inv.add("本子", 25, 2)
        self.assertEqual(inv.subtotal(), 80)

    def test_tax_rounding(self):
        for subtotal, tax in [(100, 5), (1234, 62), (980, 49), (17, 1)]:
            inv = Invoice()
            inv.add("品項", subtotal)
            self.assertEqual(inv.tax(), tax)

    def test_total(self):
        inv = Invoice()
        inv.add("品項", 100)
        self.assertEqual(inv.total(), 105)


if __name__ == "__main__":
    unittest.main()
