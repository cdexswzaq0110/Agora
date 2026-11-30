from pager import paginate


def test_first_page_is_page_one():
    assert paginate([1, 2, 3, 4, 5], 1, 2) == [1, 2]
