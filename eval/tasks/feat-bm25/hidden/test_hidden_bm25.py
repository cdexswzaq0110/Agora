import math

import pytest

from bm25 import BM25Index
from tokens import tokenize

DOCS = [
    "BM25 is a ranking function used by search engines",
    "Dense retrieval uses vectors and embeddings for search",
    "Hybrid search combines BM25 with dense vectors",
    "Cooking pasta needs salt and water",
    "search search search engines engines",
]


def reference_score(docs, query, doc_id, k1=1.5, b=0.75):
    toks = [tokenize(d) for d in docs]
    n = len(docs)
    avgdl = sum(len(t) for t in toks) / n
    d = toks[doc_id]
    total = 0.0
    for t in tokenize(query):
        df = sum(1 for x in toks if t in x)
        idf = math.log(1 + (n - df + 0.5) / (df + 0.5))
        f = d.count(t)
        total += idf * f * (k1 + 1) / (f + k1 * (1 - b + b * len(d) / avgdl))
    return total


@pytest.mark.parametrize("query", ["bm25 search", "dense vectors", "search search", "pasta", "engines BM25 hybrid"])
def test_scores_match_the_formula(query):
    idx = BM25Index(DOCS)
    for i in range(len(DOCS)):
        assert idx.score(query, i) == pytest.approx(reference_score(DOCS, query, i), rel=1e-9, abs=1e-12)


def test_parameters_are_used():
    idx = BM25Index(DOCS, k1=0.9, b=0.4)
    for i in range(len(DOCS)):
        assert idx.score("hybrid search", i) == pytest.approx(reference_score(DOCS, "hybrid search", i, 0.9, 0.4), rel=1e-9)


def test_search_orders_by_score_and_drops_zero():
    idx = BM25Index(DOCS)
    results = idx.search("pasta salt")
    assert [i for i, _ in results] == [3]
    assert results[0][1] > 0


def test_search_ranking_and_top_k():
    idx = BM25Index(DOCS)
    results = idx.search("bm25 vectors", top_k=2)
    expected = sorted(((i, reference_score(DOCS, "bm25 vectors", i)) for i in range(len(DOCS))), key=lambda x: (-x[1], x[0]))
    expected = [x for x in expected if x[1] > 0][:2]
    assert [i for i, _ in results] == [i for i, _ in expected]
    assert len(results) == 2


def test_ties_break_by_doc_id():
    idx = BM25Index(["alpha beta", "alpha beta", "gamma"])
    assert [i for i, _ in idx.search("alpha")] == [0, 1]


def test_no_match_and_empty_index():
    assert BM25Index(DOCS).search("zebra") == []
    assert BM25Index([]).search("anything") == []
