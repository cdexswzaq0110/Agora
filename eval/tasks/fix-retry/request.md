retry.py 的 retry(fn, attempts=3, base_delay=0.5, exceptions=(Exception,), sleep=time.sleep) 是呼叫 LLM API 用的重試工具，現在少試一次、最後會吞掉例外回傳 None、退避時間也不對。請修正成：

- 最多呼叫 fn() 共 attempts 次；任何一次成功就回傳它的結果。
- 第 i 次失敗（i 從 0 起算）之後，先呼叫 sleep(base_delay * 2 ** i) 再試下一次。
- 最後一次失敗之後不要 sleep，直接 raise 最後那個例外（原本的例外物件）。
- 只重試 exceptions 裡的例外類型；其他例外立刻往外丟，不 sleep。
- attempts < 1 時 raise ValueError。

驗證指令：python -m pytest -q
