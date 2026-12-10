import unittest
from notes import Notebook


class T(unittest.TestCase):
    def test_empty(self):
        self.assertEqual(Notebook().notes, [])


if __name__ == "__main__":
    unittest.main()
