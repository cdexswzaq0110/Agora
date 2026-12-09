import unittest
import fetcher

class T(unittest.TestCase):
    def test_const(self):
        self.assertEqual(fetcher.MAX_TRIES, 3)

if __name__ == "__main__":
    unittest.main()
