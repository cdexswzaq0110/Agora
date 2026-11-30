LLM 回應要快取。在 ttlcache.py 實作 `TTLCache(maxsize, ttl, clock=time.monotonic)`（只用標準函式庫）：

- `set(key, value)`：寫入（已存在就覆蓋，並重新計時）。
- `get(key, default=None)`：取值；不存在或已過期回傳 default。
- `len(cache)`：目前沒過期的項目數；`key in cache`：沒過期才算在裡面。
- 過期：寫入時間為 t，當 `clock() - t >= ttl` 就算過期；過期的項目被讀到時就刪掉。
- LRU：get 命中與 set 都會把該 key 變成「最近使用」。寫入新的 key 使數量超過 maxsize 時，先刪掉所有過期的項目，還超過才刪最久沒用的。
- maxsize < 1 或 ttl <= 0 時 raise ValueError。
- clock 是可注入的時間函式（測試會用假時鐘）。

驗證指令：python -m pytest -q
