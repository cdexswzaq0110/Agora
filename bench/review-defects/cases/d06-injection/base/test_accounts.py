import unittest
import accounts

class T(unittest.TestCase):
    def test_empty(self):
        self.assertEqual(accounts.users, {})

if __name__ == "__main__":
    unittest.main()
