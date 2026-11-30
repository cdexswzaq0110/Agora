from retry import retry


def test_succeeds_on_second_attempt():
    calls = []

    def flaky():
        calls.append(1)
        if len(calls) < 2:
            raise ConnectionError("temporary")
        return "ok"

    assert retry(flaky, attempts=2, sleep=lambda s: None) == "ok"
