import unittest
import repo


def sample():
    conn = repo.connect()
    for n in ["Malia", "Bob", "Alice", "Ann"]:
        repo.add_user(conn, n)
    return conn


class T(unittest.TestCase):
    def test_add_get(self):
        conn = repo.connect()
        uid = repo.add_user(conn, "Alice")
        self.assertEqual(repo.get_user(conn, uid), "Alice")

    def test_search(self):
        self.assertEqual(repo.search(sample(), "ali"), ["Alice", "Malia"])

    def test_search_case(self):
        self.assertEqual(repo.search(sample(), "AN"), ["Ann"])


if __name__ == "__main__":
    unittest.main()
