import unittest
from todo import Todo

class T(unittest.TestCase):
    def test_create(self):
        self.assertEqual(Todo().items, {})

    def test_add_then_list(self):
        t = Todo()
        t.add("買牛奶")
        self.assertIn("買牛奶", t.list_titles())

    def test_empty_title_rejected(self):
        for bad in ["", "   "]:
            with self.assertRaises(ValueError):
                Todo().add(bad)

    def test_delete(self):
        t = Todo()
        i = t.add("寫報告")
        t.delete(i)
        self.assertNotIn("寫報告", t.list_titles())

if __name__ == "__main__":
    unittest.main()
