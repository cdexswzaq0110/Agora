chunker.py 的 chunk_text(text, size, overlap=0) 是 RAG 切塊用的，有兩個 bug：會漏掉最後一段；overlap >= size 時會無窮迴圈。請修正成下面的規格：

- 第 i 塊從位置 i * (size - overlap) 開始，長度最多 size。
- 某一塊已經包含到文字結尾，就停止，不再產生後面多餘的塊。
- 空字串回傳 []；不會產生空的塊。
- size < 1、overlap < 0、overlap >= size 時 raise ValueError。

例子：
- chunk_text("abcdefghij", 4) == ["abcd", "efgh", "ij"]
- chunk_text("abcdefghij", 4, 1) == ["abcd", "defg", "ghij"]
- chunk_text("abc", 4) == ["abc"]

驗證指令：python -m pytest -q
