textsplit.py 的 tokenize(text) 是搜尋用的分詞，現在只用空白切，標點會黏在詞上、中文整句變成一個詞。請改成：

- 連續的英文字母或數字（A–Z、a–z、0–9）是一個詞，轉小寫。
- 連續的中文字（Unicode U+4E00–U+9FFF）產生相鄰兩字的 bigram；這一段只有一個字時就輸出那個字。
- 其他字元（空白、標點、全形標點、符號、連字號）都是分隔。
- 依出現順序輸出，重複的也保留。

例子：
- tokenize("Hello, World!") == ["hello", "world"]
- tokenize("請假規定") == ["請假", "假規", "規定"]
- tokenize("GPT-4 的效果") == ["gpt", "4", "的效", "效果"]
- tokenize("A 字") == ["a", "字"]

驗證指令：python -m pytest -q
