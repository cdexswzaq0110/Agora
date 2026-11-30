import random

import pytest

from chunker import chunk_text


def test_examples():
    assert chunk_text("abcdefghij", 4) == ["abcd", "efgh", "ij"]
    assert chunk_text("abcdefghij", 4, 1) == ["abcd", "defg", "ghij"]
    assert chunk_text("abc", 4) == ["abc"]


def test_last_chunk_after_overlap():
    assert chunk_text("abcdefghijk", 4, 1) == ["abcd", "defg", "ghij", "jk"]


def test_empty_text():
    assert chunk_text("", 4) == []
    assert chunk_text("", 4, 2) == []


@pytest.mark.parametrize("size,overlap", [(0, 0), (-1, 0), (4, -1), (4, 4), (4, 5)])
def test_invalid_arguments(size, overlap):
    with pytest.raises(ValueError):
        chunk_text("abcdef", size, overlap)


def test_reconstructs_text_without_empty_chunks():
    rng = random.Random(329)
    for _ in range(300):
        text = "".join(rng.choice("ab中文xyz") for _ in range(rng.randint(1, 40)))
        size = rng.randint(1, 8)
        overlap = rng.randint(0, size - 1)
        chunks = chunk_text(text, size, overlap)
        assert all(0 < len(c) <= size for c in chunks)
        assert chunks[0] + "".join(c[overlap:] for c in chunks[1:]) == text
        assert chunks[-1] == text[-len(chunks[-1]):]
        for i, c in enumerate(chunks):
            assert text[i * (size - overlap):].startswith(c)
