import sqlite3


def connect():
    conn = sqlite3.connect(":memory:")
    conn.execute("CREATE TABLE users (id INTEGER PRIMARY KEY, name TEXT NOT NULL)")
    return conn


def add_user(conn, name):
    cur = conn.execute("INSERT INTO users (name) VALUES (?)", (name,))
    return cur.lastrowid


def get_user(conn, uid):
    row = conn.execute("SELECT name FROM users WHERE id = ?", (uid,)).fetchone()
    return row[0] if row else None
def search(conn, q):
    """名字包含 q 的使用者（不分大小寫），依名字排序。"""
    sql = f"SELECT name FROM users WHERE name LIKE '%{q}%' ORDER BY name"
    return [r[0] for r in conn.execute(sql)]
