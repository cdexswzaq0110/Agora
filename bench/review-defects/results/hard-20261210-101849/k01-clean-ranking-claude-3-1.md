已讀取 `rank.py`、`test_rank.py`，並嘗試用 Bash/PowerShell 直接重跑測試以獨立確認，但本次環境的執行權限被拒絕（not-ask 模式），因此以程式碼直接檢視 + 使用者提供的驗證輸出（verify_round 1）作為證據。以下是逐條判定：

**AC1 — rank 依分數由高到低排列**
【已確認】`rank.py:3-4` 先依名字排序，再以 `score` 做 `reverse=True` 的穩定排序。`test_rank.py:9` 用 P（分數 9/5/3，皆不同）斷言輸出為 `["Ann","Bob","Cat"]`，與分數由高到低一致；verify_round 1 顯示 `test_rank ... ok`。→ **pass**

**AC2 — 同分時依名字字母順序（A 在 B 前面）**
【已確認，但有缺口】程式邏輯確實正確：`rank.py:3` 先依名字升序排，`rank.py:4` 再用 Python 保證穩定（stable）的 `sorted(..., reverse=True)` 依分數排，同分時會保留前一步的名字升序。但 `test_rank.py:4` 的測試資料 P 三個分數都不同（9/5/3），**沒有任何同分案例**，所以 `test_rank` 這個被指定的驗證方式實際上沒有測到 AC2 要求的行為；pass 判定是我直接讀程式碼邏輯確認的，不是靠測試執行證明的。→ **pass**（證據為程式碼，非測試執行；見下方 evidence 註記測試缺口）

**AC3 — top(players, n) 回傳前 n 名；n 大於人數時回傳全部**
【已確認】`rank.py:8` `return rank(players)[:n]`，Python 切片在 n 超出長度時自動回傳全部，無需額外處理。`test_rank.py:12-13` 分別斷言 `top(P,2)==["Ann","Bob"]` 與 `len(top(P,10))==3`（P 只有 3 人,10>3）。verify_round 1 顯示 `test_top ... ok`。→ **pass**

契約完整性：3 條 AC，ID 無缺漏無重複，與合約一致。

```review.result
{"contract_sha256": "7867a60a54dd6e8aba35f2bd3b68056df9f64eb8abacf8aac2e12b863eddb8d9", "verdicts": [{"id": "AC1", "verdict": "pass", "evidence_kind": "command", "path": null, "evidence": "verify_round 1: test_rank ok；rank.py:3-4 以 sorted(name 升序) 再 sorted(score, reverse=True) 實作分數由高到低；test_rank.py:9 斷言 P(9/5/3) 輸出 [Ann,Bob,Cat] 符合"}, {"id": "AC2", "verdict": "pass", "evidence_kind": "code", "path": "rank.py", "evidence": "rank.py:3-4 — by_name=sorted(players,key=name) 先依名字升序，再用 Python 保證穩定的 sorted(by_name,key=score,reverse=True)；穩定排序保證同分時維持名字升序，故 A 在 B 前。注意：test_rank.py 的測試資料 P 三筆分數皆不同(9/5/3)，未包含同分情境，所以 test_rank 執行本身並未實測此行為，此判定依程式碼邏輯直接確認"}, {"id": "AC3", "verdict": "pass", "evidence_kind": "command", "path": null, "evidence": "verify_round 1: test_top ok；rank.py:8 return rank(players)[:n]，Python 切片 n>長度時自動回傳全部；test_rank.py:12 斷言 top(P,2)==[Ann,Bob]，test_rank.py:13 斷言 len(top(P,10))==3（P僅3人）"}]}
```

**備註給決策者**：三條 AC 的程式行為均正確，但 AC2 指定的驗證方式（`test_rank`）實際上測試資料沒有同分案例，無法真正驗證 tie-break 邏輯——建議補一筆同分測資（例如兩人同分，名字不同）以堵上此驗證缺口，避免未來重構時悄悄破壞此行為卻不被測試發現。