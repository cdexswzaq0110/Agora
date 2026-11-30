import pytest

from retry import retry


class Flaky:
    def __init__(self, failures, exc=ConnectionError, result="ok"):
        self.failures = failures
        self.exc = exc
        self.result = result
        self.calls = 0
        self.raised = []

    def __call__(self):
        self.calls += 1
        if self.calls <= self.failures:
            e = self.exc(f"fail {self.calls}")
            self.raised.append(e)
            raise e
        return self.result


def test_success_after_two_failures_with_exponential_backoff():
    sleeps = []
    fn = Flaky(2)
    assert retry(fn, attempts=3, base_delay=0.5, sleep=sleeps.append) == "ok"
    assert fn.calls == 3
    assert sleeps == [0.5, 1.0]


def test_raises_the_last_exception_without_a_final_sleep():
    sleeps = []
    fn = Flaky(10)
    with pytest.raises(ConnectionError) as info:
        retry(fn, attempts=3, base_delay=1, sleep=sleeps.append)
    assert info.value is fn.raised[-1]
    assert str(info.value) == "fail 3"
    assert fn.calls == 3
    assert sleeps == [1, 2]


def test_other_exceptions_are_not_retried():
    sleeps = []
    fn = Flaky(5, exc=KeyError)
    with pytest.raises(KeyError):
        retry(fn, attempts=4, exceptions=(ConnectionError, TimeoutError), sleep=sleeps.append)
    assert fn.calls == 1
    assert sleeps == []


def test_single_attempt_never_sleeps():
    sleeps = []
    fn = Flaky(1)
    with pytest.raises(ConnectionError):
        retry(fn, attempts=1, sleep=sleeps.append)
    assert sleeps == []


def test_first_try_success():
    sleeps = []
    assert retry(Flaky(0, result=42), sleep=sleeps.append) == 42
    assert sleeps == []


@pytest.mark.parametrize("attempts", [0, -2])
def test_invalid_attempts(attempts):
    with pytest.raises(ValueError):
        retry(lambda: 1, attempts=attempts, sleep=lambda s: None)
