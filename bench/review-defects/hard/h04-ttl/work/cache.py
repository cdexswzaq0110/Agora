import time


class TTLCache:
    """簡單的過期快取：存入超過 ttl 秒的值視為不存在。"""

    def __init__(self, ttl, clock=time.monotonic):
        self.ttl = ttl
        self.clock = clock
        self._data = {}

    def set(self, key, value):
        self._data[key] = (value, self.clock() + self.ttl)

    def get(self, key, default=None):
        item = self._data.get(key)
        if item is None:
            return default
        value, expires_at = item
        if self.clock() - expires_at > self.ttl:
            del self._data[key]
            return default
        return value

    def delete(self, key):
        self._data.pop(key, None)
