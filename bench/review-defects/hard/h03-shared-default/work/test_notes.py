import unittest
from notes import Notebook


class T(unittest.TestCase):
    def test_empty(self):
        self.assertEqual(Notebook().notes, [])

    def test_new_with_tags(self):
        n = Notebook().new("會議", ["Work", "work", "Q3"])
        self.assertEqual(n.tags, ["work", "q3"])

    def test_add_tag(self):
        nb = Notebook()
        a = nb.new("a", ["x"])
        b = nb.new("b", ["z"])
        a.add_tag("Y")
        self.assertEqual(a.tags, ["x", "y"])
        self.assertEqual(b.tags, ["z"])

    def test_by_tag(self):
        nb = Notebook()
        nb.new("a", ["x"])
        nb.new("b", ["x", "y"])
        nb.new("c", ["y"])
        self.assertEqual([n.title for n in nb.by_tag("X")], ["a", "b"])


if __name__ == "__main__":
    unittest.main()
