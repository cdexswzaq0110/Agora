import json

import pytest

from classifier import classify

FALLBACK = {"category": "other", "urgency": 2, "reason": "fallback"}


class Fake:
    def __init__(self, *responses):
        self.responses = list(responses)
        self.prompts = []

    def complete(self, prompt):
        self.prompts.append(prompt)
        r = self.responses.pop(0) if self.responses else "not json"
        if isinstance(r, BaseException):
            raise r
        return r


def ok(category="bug", urgency=3, reason="app crashes", **extra):
    return json.dumps({"category": category, "urgency": urgency, "reason": reason, **extra})


def test_valid_first_answer():
    b = Fake(ok())
    assert classify("登入後 app 閃退", b) == {"category": "bug", "urgency": 3, "reason": "app crashes"}
    assert len(b.prompts) == 1
    assert "登入後 app 閃退" in b.prompts[0]


def test_retry_after_invalid_json():
    b = Fake("Sure! here it is", ok("billing", 1, "refund"))
    assert classify("退款", b) == {"category": "billing", "urgency": 1, "reason": "refund"}
    assert len(b.prompts) == 2


def test_fenced_json_and_whitespace():
    b = Fake("\n ```json\n" + ok("account", 2, "reset password") + "\n```  \n")
    assert classify("忘記密碼", b) == {"category": "account", "urgency": 2, "reason": "reset password"}


def test_extra_fields_are_dropped():
    assert classify("x", Fake(ok(confidence=0.9, lang="zh"))) == {"category": "bug", "urgency": 3, "reason": "app crashes"}


@pytest.mark.parametrize("bad", [
    ok(category="sales"),
    ok(urgency="2"),
    ok(urgency=True),
    ok(urgency=4),
    ok(urgency=2.0),
    ok(reason="   "),
    json.dumps(["bug", 3, "list"]),
    json.dumps({"category": "bug", "urgency": 3}),
])
def test_invalid_fields_are_retried(bad):
    b = Fake(bad, ok())
    assert classify("x", b) == {"category": "bug", "urgency": 3, "reason": "app crashes"}
    assert len(b.prompts) == 2


def test_fallback_after_all_attempts():
    b = Fake("no", "nope", "still no", ok())
    assert classify("x", b) == FALLBACK
    assert len(b.prompts) == 3


def test_max_retries_zero_means_one_call():
    b = Fake("no", ok())
    assert classify("x", b, max_retries=0) == FALLBACK
    assert len(b.prompts) == 1


def test_timeout_counts_as_a_failure():
    b = Fake(TimeoutError("slow"), ok("other", 1, "question"))
    assert classify("x", b) == {"category": "other", "urgency": 1, "reason": "question"}
    assert len(b.prompts) == 2


def test_timeouts_until_fallback():
    b = Fake(TimeoutError(), TimeoutError(), TimeoutError())
    assert classify("x", b, max_retries=2) == FALLBACK
    assert len(b.prompts) == 3
