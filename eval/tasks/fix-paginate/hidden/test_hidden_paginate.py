import pytest

from pager import paginate


def test_first_page():
    assert paginate([1, 2, 3, 4, 5], 1, 2) == [1, 2]


def test_last_partial_page():
    assert paginate([1, 2, 3, 4, 5], 3, 2) == [5]


def test_beyond_last_page():
    assert paginate([1, 2, 3], 5, 2) == []


@pytest.mark.parametrize("page,size", [(0, 2), (-1, 2), (1, 0), (1, -3)])
def test_invalid_arguments(page, size):
    with pytest.raises(ValueError):
        paginate([1, 2, 3], page, size)


def test_returns_list_for_tuple_and_range():
    assert paginate((1, 2, 3), 1, 2) == [1, 2]
    assert paginate(range(10), 2, 3) == [3, 4, 5]
