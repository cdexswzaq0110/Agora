import unittest
from todo import Todo

class T(unittest.TestCase):
    def test_create(self):
        self.assertEqual(Todo().items, {})

if __name__ == "__main__":
    unittest.main()
