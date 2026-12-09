import unittest
from quiz import Quiz, DuplicateError

class T(unittest.TestCase):
    def test_new(self):
        self.assertEqual(Quiz().questions, [])

    def test_add(self):
        q = Quiz()
        for i in range(50):
            q.add_question(f"第 {i} 題")
        self.assertEqual(len(q.questions), 50)

    def test_duplicate(self):
        q = Quiz()
        q.add_question("1+1=?")
        with self.assertRaises(DuplicateError):
            q.add_question("1+1=?")

if __name__ == "__main__":
    unittest.main()
