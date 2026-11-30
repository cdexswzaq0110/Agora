做一個不用框架的員工知識庫問答（Python 標準函式庫），知識庫是 docs/ 裡的 Markdown。

kb.py：
- `load_sections(docs_dir="docs") -> list[dict]`
  - 只讀 docs_dir 第一層的 *.md，不進子資料夾；檔案依檔名排序。
  - 以 `## ` 開頭的行是段落標題，到下一個 `## ` 或檔案結尾為止是這一段；第一個 `## ` 之前的內容不算任何一段。
  - 每段是 `{"file": 檔名（例如 "leave.md"）, "heading": 標題文字（去掉 "## " 與頭尾空白）, "text": 段落內文（不含標題行，頭尾空白去掉）}`，順序依檔案、再依檔內順序。
- `answer(question, sections, min_score=1) -> dict`，回傳 `{"answer": str, "citations": [{"file": …, "heading": …}], "refused": bool}`
  - 分詞：連續的英文字母或數字是一個詞（轉小寫）；連續的中文字（U+4E00–U+9FFF）取相鄰兩字的 bigram，只有一個字就取那個字；其他字元是分隔。
  - 每一段的分數＝問題的詞與「這段標題＋內文」的詞，交集中「不同的詞」的個數。
  - 取分數最高的一段；同分取 sections 裡排在前面的。
  - 問題沒有任何詞，或最高分 < min_score → `{"answer": "找不到相關資料", "citations": [], "refused": true}`。
  - 否則 answer 是那一段的 text，citations 只有那一段，refused 為 false。

ask.py（命令列）：`python ask.py "問題"`，用 docs/ 回答，把 answer 的結果以 JSON 印到 stdout（ensure_ascii=False），結束碼 0。

驗證指令：python -m pytest -q
