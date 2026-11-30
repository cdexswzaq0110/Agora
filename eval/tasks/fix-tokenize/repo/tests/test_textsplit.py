from textsplit import tokenize


def test_punctuation_is_a_separator():
    assert tokenize("Hello, World!") == ["hello", "world"]
