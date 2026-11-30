from tokens import tokenize


def test_tokenize():
    assert tokenize("Hybrid search: BM25 + vectors") == ["hybrid", "search", "bm25", "vectors"]
