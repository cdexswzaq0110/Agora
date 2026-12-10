import unittest
from orders import place_order


class T(unittest.TestCase):
    def test_place_order(self):
        db = {}
        oid = place_order(db, "amy@example.com", [("筆", 10, 3)])
        self.assertEqual(db[oid]["total"], 30)


if __name__ == "__main__":
    unittest.main()
