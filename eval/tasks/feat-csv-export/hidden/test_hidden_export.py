import csv

import pytest

from export import export_csv


def read(path):
    with open(path, encoding="utf-8", newline="") as f:
        return list(csv.reader(f))


def test_header_order_and_missing_fields(tmp_path):
    p = tmp_path / "out.csv"
    n = export_csv([{"id": 1, "name": "a"}, {"name": "b", "dept": "IT"}, {"id": 3}], p)
    assert n == 3
    assert read(p) == [["id", "name", "dept"], ["1", "a", ""], ["", "b", "IT"], ["3", "", ""]]


def test_none_and_non_string_values(tmp_path):
    p = tmp_path / "out.csv"
    export_csv([{"a": None, "b": 2.5, "c": True}], p)
    assert read(p) == [["a", "b", "c"], ["", "2.5", "True"]]


def test_quoting_and_unicode(tmp_path):
    p = tmp_path / "out.csv"
    rows = [{"text": 'he said "hi", then left', "note": "第一行\n第二行", "名稱": "請假規定"}]
    export_csv(rows, p)
    assert read(p) == [["text", "note", "名稱"], ['he said "hi", then left', "第一行\n第二行", "請假規定"]]


def test_utf8_without_bom(tmp_path):
    p = tmp_path / "out.csv"
    export_csv([{"名稱": "測試"}], p)
    data = p.read_bytes()
    assert not data.startswith(b"\xef\xbb\xbf")
    assert "名稱".encode("utf-8") in data


def test_empty_rows_raise_and_create_nothing(tmp_path):
    p = tmp_path / "out.csv"
    with pytest.raises(ValueError):
        export_csv([], p)
    assert not p.exists()
