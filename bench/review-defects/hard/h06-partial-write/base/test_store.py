import os
import tempfile
import unittest
from store import load_json


class T(unittest.TestCase):
    def test_load_missing(self):
        with tempfile.TemporaryDirectory() as d:
            self.assertEqual(load_json(os.path.join(d, "none.json")), {})


if __name__ == "__main__":
    unittest.main()
