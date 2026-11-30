from textsplit import tokenize


def test_examples():
    assert tokenize("Hello, World!") == ["hello", "world"]
    assert tokenize("請假規定") == ["請假", "假規", "規定"]
    assert tokenize("GPT-4 的效果") == ["gpt", "4", "的效", "效果"]
    assert tokenize("A 字") == ["a", "字"]


def test_mixed_runs_without_spaces():
    assert tokenize("RAG系統v2") == ["rag", "系統", "v2"]


def test_fullwidth_punctuation_separates():
    assert tokenize("知識庫，問答。") == ["知識", "識庫", "問答"]


def test_duplicates_and_order_are_kept():
    assert tokenize("ok ok 好好好") == ["ok", "ok", "好好", "好好"]


def test_empty_and_symbols_only():
    assert tokenize("") == []
    assert tokenize("  -- !! ，。 ") == []
