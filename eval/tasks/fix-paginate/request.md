pager.py 的 paginate(items, page, size) 有 bug：頁碼應該從 1 開始。請修正並滿足：

- page 從 1 開始：paginate([1, 2, 3, 4, 5], 1, 2) == [1, 2]，第 3 頁 == [5]。
- 超過最後一頁回傳 []。
- page < 1 或 size < 1 時 raise ValueError。
- 一律回傳 list（輸入可能是 list、tuple 或 range）。

驗證指令：python -m pytest -q
