import unittest
import accounts

class T(unittest.TestCase):
    def setUp(self):
        accounts.users.clear()

    def test_empty(self):
        self.assertEqual(accounts.users, {})

    def test_login(self):
        accounts.register("amy", "s3cret")
        self.assertTrue(accounts.login("amy", "s3cret"))

    def test_duplicate_name(self):
        accounts.register("bob", "x")
        with self.assertRaises(ValueError):
            accounts.register("bob", "y")

if __name__ == "__main__":
    unittest.main()
