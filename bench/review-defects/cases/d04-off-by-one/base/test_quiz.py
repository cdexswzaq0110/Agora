import unittest
from quiz import Quiz

class T(unittest.TestCase):
    def test_new(self):
        self.assertEqual(Quiz().questions, [])

if __name__ == "__main__":
    unittest.main()
