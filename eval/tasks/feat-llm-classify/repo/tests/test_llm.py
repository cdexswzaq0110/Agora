import pytest

from llm import LLMBackend


def test_base_backend_is_abstract():
    with pytest.raises(NotImplementedError):
        LLMBackend().complete("hi")
