import os
import tempfile
import unittest
from store import load_json, save_json


class T(unittest.TestCase):
    def test_roundtrip(self):
        with tempfile.TemporaryDirectory() as d:
            p = os.path.join(d, "s.json")
            self.assertTrue(save_json(p, {"名字": "小明", "n": [1, 2]}))
            self.assertEqual(load_json(p), {"名字": "小明", "n": [1, 2]})

    def test_load_missing(self):
        with tempfile.TemporaryDirectory() as d:
            self.assertEqual(load_json(os.path.join(d, "none.json")), {})

    def test_save_failure(self):
        with tempfile.TemporaryDirectory() as d:
            p = os.path.join(d, "s.json")
            self.assertFalse(save_json(p, {"bad": object()}))


if __name__ == "__main__":
    unittest.main()
