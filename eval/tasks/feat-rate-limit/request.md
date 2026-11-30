呼叫 LLM API 前要限流。在 ratelimit.py 實作 `TokenBucket(rate, capacity, clock=time.monotonic)`（只用標準函式庫）：

- 一開始是滿的（capacity 個 token）。
- 每秒補充 rate 個 token，最多到 capacity（可以有小數）。
- `allow(cost=1) -> bool`：先依經過的時間補充，夠扣就扣掉 cost 並回傳 True；不夠就回傳 False，而且不扣。
- `tokens` 屬性：補充後目前的 token 數（float）。
- rate <= 0、capacity < 1、cost <= 0、cost > capacity 都 raise ValueError。
- clock 是可注入的時間函式（測試會用假時鐘），不要 sleep。

驗證指令：python -m pytest -q
