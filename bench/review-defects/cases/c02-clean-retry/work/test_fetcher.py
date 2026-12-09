import unittest
import fetcher

class T(unittest.TestCase):
    def test_const(self):
        self.assertEqual(fetcher.MAX_TRIES, 3)

    def test_fetch_ok(self):
        self.assertEqual(fetcher.fetch("https://a.test", lambda u: "內容"), "內容")

    def test_bad_scheme(self):
        with self.assertRaises(ValueError):
            fetcher.fetch("ftp://a.test", lambda u: "x")

if __name__ == "__main__":
    unittest.main()
