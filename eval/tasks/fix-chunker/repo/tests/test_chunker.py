from chunker import chunk_text


def test_keeps_the_last_chunk():
    assert chunk_text("abcdefghij", 4) == ["abcd", "efgh", "ij"]
