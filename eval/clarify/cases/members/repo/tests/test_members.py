from members import connect


def test_schema():
    assert connect(":memory:").execute("SELECT count(*) FROM members").fetchone() == (0,)
