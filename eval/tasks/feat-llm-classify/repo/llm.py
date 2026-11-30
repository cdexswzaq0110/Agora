class LLMBackend:
    """One LLM call: prompt in, text out. Real implementations wrap an HTTP API."""

    def complete(self, prompt: str) -> str:
        raise NotImplementedError
