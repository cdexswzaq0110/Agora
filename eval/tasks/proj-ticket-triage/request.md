做一個客服工單分流的命令列工具（Python 標準函式庫）：`python triage.py <tickets.jsonl> <rules.json>`

輸入：
- tickets.jsonl：每行一個 `{"id": 字串, "text": 字串}`；空白行略過。
- rules.json：`{"categories": {"<分類名>": ["關鍵字", ...], ...}}`，分類的先後順序有意義。

處理：
1. 去重：把 text 轉小寫、只留 `str.isalnum()` 為 True 的字元，結果相同的工單視為重複。每組重複只保留檔案中最早的那一筆，其餘列為重複、不參與分類。
2. 分類（只對保留的工單）：text 轉小寫後包含某分類的任一關鍵字（關鍵字也轉小寫）就屬於該分類；同時符合多個分類時取 rules 裡排最前面的；都不符合就是 "unassigned"。

輸出：stdout 印一個 JSON 物件（ensure_ascii=False），結束碼 0：
```
{
  "total": 讀到的工單數,
  "unique": 保留的工單數,
  "counts": {"<每個分類>": 數量, ..., "unassigned": 數量},
  "duplicates": [["保留的 id", "重複的 id", ...], ...],
  "unassigned": ["id", ...]
}
```
- counts 要列出 rules 裡每一個分類（沒有工單就是 0），unassigned 一定要有。
- duplicates 只列有重複的組；組的順序依保留那筆在檔案中的位置，組內依檔案順序。
- unassigned 依檔案順序。

錯誤：
- 某一行不是 JSON、不是物件、缺 id 或 text、或 id／text 不是字串 → 在 stderr 印出含行號（從 1 起算）的錯誤訊息，結束碼 2，stdout 不輸出任何東西。
- 檔案不存在 → 結束碼 2。

驗證指令：python -m pytest -q
