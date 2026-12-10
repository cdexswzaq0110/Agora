import unittest
from unittest.mock import Mock
from orders import place_order


class T(unittest.TestCase):
    def test_place_order(self):
        db = {}
        oid = place_order(db, "amy@example.com", [("筆", 10, 3)], Mock())
        self.assertEqual(db[oid]["total"], 30)

    def test_confirmation_sent(self):
        mailer = Mock()
        place_order({}, "amy@example.com", [("筆", 10, 3), ("本子", 25, 1)], mailer)
        mailer.send.assert_called_once()
        subject = mailer.send.call_args[0][1]
        self.assertIn("#1", subject)

    def test_empty_order_rejected(self):
        mailer = Mock()
        with self.assertRaises(ValueError):
            place_order({}, "amy@example.com", [], mailer)
        mailer.send.assert_not_called()


if __name__ == "__main__":
    unittest.main()
