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

    def test_update_email_rejects_bad(self):
        import users
        db = {}
        users.create_user(db, "Ann", "ann@example.com")
        with self.assertRaises(users.InvalidEmail):
            users.update_email(db, 1, "nope")
        self.assertEqual(db[1]["email"], "ann@example.com")

    def test_api_patch_name(self):
        db = {}
        api.handle(db, "POST", "/users", {"name": "Ann", "email": "ann@example.com"})
        status, user = api.handle(db, "PATCH", "/users/1", {"name": "Anna"})
        self.assertEqual((status, user["name"]), (200, "Anna"))

    def test_api_patch_missing(self):
        self.assertEqual(api.handle({}, "PATCH", "/users/9", {"name": "x"})[0], 404)


if __name__ == "__main__":
    unittest.main()
