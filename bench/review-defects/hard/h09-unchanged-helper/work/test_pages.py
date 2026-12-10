import os
import tempfile
import unittest
from pages import save_page


class T(unittest.TestCase):
    def test_save_page(self):
        with tempfile.TemporaryDirectory() as d:
            p = save_page(d, "Hello World", "內容")
            self.assertEqual(p, os.path.join(d, "pages", "hello-world.md"))
            with open(p, encoding="utf-8") as f:
                self.assertEqual(f.read(), "內容")

    def test_overwrite(self):
        with tempfile.TemporaryDirectory() as d:
            save_page(d, "a", "舊")
            p = save_page(d, "a", "新")
            with open(p, encoding="utf-8") as f:
                self.assertEqual(f.read(), "新")


if __name__ == "__main__":
    unittest.main()
