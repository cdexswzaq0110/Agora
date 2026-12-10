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
