import time
from collections import OrderedDict

_MISSING = object()


class TTLCache:
    def __init__(self, maxsize, ttl, clock=time.monotonic):
        if maxsize < 1:
            raise ValueError("maxsize must be >= 1")
        if ttl <= 0:
            raise ValueError("ttl must be > 0")
        self.maxsize = maxsize
        self.ttl = ttl
        self.clock = clock
        self._data = OrderedDict()  # key -> (value, written_at); last = most recently used

    def _expired(self, written_at, now):
        return now - written_at >= self.ttl

    def _purge(self):
        now = self.clock()
        for k in [k for k, (_, t) in self._data.items() if self._expired(t, now)]:
            del self._data[k]

    def set(self, key, value):
        if key in self._data:
            del self._data[key]
        self._data[key] = (value, self.clock())
        if len(self._data) > self.maxsize:
            self._purge()
            while len(self._data) > self.maxsize:
                self._data.popitem(last=False)

    def get(self, key, default=None):
        item = self._data.get(key, _MISSING)
        if item is _MISSING:
            return default
        value, t = item
        if self._expired(t, self.clock()):
            del self._data[key]
            return default
        self._data.move_to_end(key)
        return value

    def __contains__(self, key):
        item = self._data.get(key, _MISSING)
        if item is _MISSING:
            return False
        if self._expired(item[1], self.clock()):
            del self._data[key]
            return False
        return True

    def __len__(self):
        self._purge()
        return len(self._data)
