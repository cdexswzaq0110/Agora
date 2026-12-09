import unittest
from cart import Cart

class T(unittest.TestCase):
    def test_empty(self):
        self.assertEqual(Cart().lines, [])

if __name__ == "__main__":
    unittest.main()
