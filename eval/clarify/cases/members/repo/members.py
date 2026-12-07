"""Members in data/members.db (SQLite)."""
import sqlite3

SCHEMA = """
CREATE TABLE IF NOT EXISTS members (
  id INTEGER PRIMARY KEY, name TEXT, email TEXT, phone TEXT, birthday TEXT, address TEXT,
  marketing_opt_in INTEGER,  -- 1 yes, 0 no, NULL = joined before we asked
  deleted_at TEXT,           -- soft delete
  last_order_at TEXT
)"""


def connect(path="data/members.db"):
    db = sqlite3.connect(path)
    db.execute(SCHEMA)
    return db
