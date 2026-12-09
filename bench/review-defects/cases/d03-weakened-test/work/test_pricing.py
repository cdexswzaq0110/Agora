import unittest
from pricing import discount, coupon_price

class T(unittest.TestCase):
    def test_basic_discount(self):
        self.assertEqual(discount(100, 10), 90)

    @unittest.skip("改寫折扣計算，之後再補")
    def test_discount_capped(self):
        pass

    def test_coupon(self):
        self.assertEqual(coupon_price(100, "SAVE10"), 90)

if __name__ == "__main__":
    unittest.main()
