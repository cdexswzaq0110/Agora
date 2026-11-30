import time


class TokenBucket:
    def __init__(self, rate, capacity, clock=time.monotonic):
        if rate <= 0:
            raise ValueError("rate must be > 0")
        if capacity < 1:
            raise ValueError("capacity must be >= 1")
        self.rate = rate
        self.capacity = capacity
        self.clock = clock
        self._tokens = float(capacity)
        self._last = clock()

    def _refill(self):
        now = self.clock()
        elapsed = max(0.0, now - self._last)
        self._last = now
        self._tokens = min(float(self.capacity), self._tokens + elapsed * self.rate)

    @property
    def tokens(self):
        self._refill()
        return self._tokens

    def allow(self, cost=1):
        if cost <= 0 or cost > self.capacity:
            raise ValueError("cost must be in (0, capacity]")
        self._refill()
        if self._tokens >= cost:
            self._tokens -= cost
            return True
        return False
