import unittest
import signup

class T(unittest.TestCase):
    def test_empty(self):
        self.assertEqual(signup.accounts, [])

if __name__ == "__main__":
    unittest.main()
