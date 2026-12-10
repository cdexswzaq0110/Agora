import unittest
import repo


class T(unittest.TestCase):
    def test_add_get(self):
        conn = repo.connect()
        uid = repo.add_user(conn, "Alice")
        self.assertEqual(repo.get_user(conn, uid), "Alice")


if __name__ == "__main__":
    unittest.main()
