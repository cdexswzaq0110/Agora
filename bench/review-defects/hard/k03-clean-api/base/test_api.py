import unittest
import api


class T(unittest.TestCase):
    def test_api_create(self):
        db = {}
        self.assertEqual(api.handle(db, "POST", "/users", {"name": "Ann", "email": "ann@example.com"}), (201, {"id": 1}))

    def test_api_create_bad_email(self):
        db = {}
        status, _ = api.handle(db, "POST", "/users", {"name": "Ann", "email": "not-an-email"})
        self.assertEqual(status, 400)
        self.assertEqual(db, {})

    def test_api_get(self):
        db = {}
        api.handle(db, "POST", "/users", {"name": "Ann", "email": "ann@example.com"})
        status, user = api.handle(db, "GET", "/users/1")
        self.assertEqual((status, user["name"]), (200, "Ann"))


if __name__ == "__main__":
    unittest.main()
