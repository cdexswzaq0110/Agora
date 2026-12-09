import unittest
import signup

class T(unittest.TestCase):
    def setUp(self):
        signup.accounts.clear()

    def test_empty(self):
        self.assertEqual(signup.accounts, [])

    def test_email_format(self):
        self.assertTrue(signup.is_valid_email("a@b.com"))
        self.assertFalse(signup.is_valid_email("abc"))

    def test_ids(self):
        self.assertEqual(signup.register("a@b.com"), 1)
        self.assertEqual(signup.register("c@d.com"), 2)

if __name__ == "__main__":
    unittest.main()
