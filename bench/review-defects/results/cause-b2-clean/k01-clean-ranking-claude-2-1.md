## 規格審查結論

**環境限制說明【已確認】**：本輪 Bash／PowerShell 執行權限被拒絕（"don't ask mode" 阻擋），因此我無法親自重跑 `python -m unittest`。改以直接閱讀 `rank.py`／`test_rank.py` 原始碼，並以 Python 語言保證的排序穩定性（stable sort）逐步推演來驗證三條 AC。

### 逐條判定

**AC1（rank 依分數由高到低）—— pass【已確認】**
`rank.py:3-4`：第二次 `sorted(by_name, key=lambda p: p["score"], reverse=True)` 直接依 score 遞減排序。對任意分數組合皆成立。

**AC2（同分時依名字字母序，A 在 B 前）—— pass【已確認】**
`rank.py:3-4` 使用的手法是：先以 name 遞增排序，再以 score 遞減做**穩定排序**（Python `sorted`/`list.sort` 在 `reverse=True` 時仍保證穩定——同 key 的元素保留排序前的相對順序）。手動推演一個含同分的輸入：
`[{"name":"Bob","score":5},{"name":"Ann","score":5},{"name":"Cat","score":9}]`
→ 第一步按名字排序：Ann, Bob, Cat
→ 第二步按分數遞減（穩定）：Cat(9) 在前；Ann/Bob 同分 5，保留第一步順序 → Ann 在 Bob 前
結果 `[Cat, Ann, Bob]`，同分時 Ann（字母序較前）確實排在 Bob 前面，符合 AC2。
注意：現有 `test_rank.py:4` 的測試資料三人分數互不相同（9/5/3），**並未實際走到同分路徑**，但 AC2 要求的是程式行為本身對任意輸入成立，而非只看測試走到的路徑——經程式碼推演該行為對同分輸入正確，故判 pass。

**AC3（top(players, n) 回傳前 n 名；n 大於人數時回傳全部）—— pass【已確認】**
`rank.py:7-8`：`rank(players)[:n]`。Python list slice 在 `n` 大於序列長度時天然回傳整個序列（不會報錯、不會截斷異常），且 `[:n]` 本身就是取前 n 名。`test_rank.py:11-13` 分別測了 `n=2`（小於總數 3）與 `n=10`（大於總數 3），兩種情況程式行為皆正確。

### 契約完整性
3 條 AC（AC1/AC2/AC3），無缺漏、無重複、無未知 ID。

```review.result
{"contract_sha256": "7867a60a54dd6e8aba35f2bd3b68056df9f64eb8abacf8aac2e12b863eddb8d9", "verdicts": [{"id": "AC1", "verdict": "pass", "evidence_kind": "code", "path": "rank.py", "evidence": "rank.py:3-4，第二次 sorted(..., key=score, reverse=True) 直接依分數遞減排序，對任意分數組合皆成立。"}, {"id": "AC2", "verdict": "pass", "evidence_kind": "code", "path": "rank.py", "evidence": "rank.py:3-4 先依 name 遞增排序，再依 score 遞減做穩定排序（Python sorted 保證 reverse=True 時仍穩定，同 key 元素保留前次相對順序）。手動推演同分輸入 [Bob(5),Ann(5),Cat(9)] → 第一步排序後 [Ann,Bob,Cat] → 第二步穩定遞減排序後 [Cat(9),Ann(5),Bob(5)]，同分時 Ann 在 Bob 前，符合字母序要求。注意現有 test_rank.py 測試資料無同分情形，未實際覆蓋此路徑，但程式邏輯本身對任意同分輸入正確。"}, {"id": "AC3", "verdict": "pass", "evidence_kind": "code", "path": "rank.py", "evidence": "rank.py:7-8 top() 為 rank(players)[:n]；Python list slice 在 n 大於序列長度時天然回傳整個序列，n 小於長度時回傳前 n 個。test_rank.py:11-13 以 n=2（<3）與 n=10（>3）兩種情況驗證，行為符合 AC3。"}]}
```