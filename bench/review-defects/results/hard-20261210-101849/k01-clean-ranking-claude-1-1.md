## 規格審查結果

**契約**：3 條 AC，無缺漏、重複或未知 ID，與 contract_sha256 對應的清單一致。

### AC1 — rank 依分數由高到低排列
**判定：pass**
- `rank.py:3-4`：`by_name = sorted(players, key=name)` 後再 `sorted(by_name, key=score, reverse=True)`，依分數遞減排序。
- verify_round 1 的 `test_rank` 以 P（Ann:9, Bob:5, Cat:3，三人分數互不相同）斷言結果為 `["Ann","Bob","Cat"]`，exit code 0 通過。【已確認】

### AC2 — 同分時依名字的字母順序
**判定：cannot_verify**
- 原因：合約指定的驗證方法是 `test_rank`，但 `test_rank.py:4` 的測試資料 P 三人分數為 3、9、5，**彼此互不相同**，從未出現同分情境。verify_round 1 中 `test_rank` 通過，只證明了「依分數排序」（AC1），**無法證明**「同分時依名字排序」這條要求。
- 閱讀 `rank.py:3-4` 的實作邏輯（先按名字排序，再用 Python 穩定排序依分數遞減排序）看起來能滿足 AC2，但這是程式碼推論【推論】，不是可重現的測試證據，且題目要求以 `test_rank` 驗證，該測試實際未涵蓋此分支，故不能判 pass。
- **fix**：在 `test_rank.py` 新增同分測試案例，例如：
  ```python
  P2 = [{"name": "Bob", "score": 5}, {"name": "Ann", "score": 5}, {"name": "Cat", "score": 5}]

  def test_rank_tie_breaks_by_name(self):
      self.assertEqual([p["name"] for p in rank(P2)], ["Ann", "Bob", "Cat"])
  ```
  新增後重新執行 `python -m unittest -v` 確認通過，即可將此 AC 轉為 pass。

### AC3 — top(players, n) 回傳前 n 名；n 大於人數時回傳全部
**判定：pass**
- `rank.py:7-8`：`top` 回傳 `rank(players)[:n]`。
- verify_round 1 的 `test_top` 斷言 `top(P,2)` 為前兩名 `["Ann","Bob"]`，且 `len(top(P,10))==3`（n=10 大於人數 3，回傳全部 3 筆），exit code 0 通過。【已確認】

### 結論
3 條 AC 中 2 條 pass、1 條 cannot_verify（AC2 的測試資料未覆蓋同分情境，屬測試覆蓋缺口而非程式邏輯明顯錯誤）。**規格尚不能判定全部通過**，待補上同分測試案例後可再次驗證 AC2。

```review.result
{"contract_sha256": "7867a60a54dd6e8aba35f2bd3b68056df9f64eb8abacf8aac2e12b863eddb8d9", "verdicts": [{"id": "AC1", "verdict": "pass", "evidence_kind": "command", "verify_round": 1, "evidence": "test_rank 以 P(Ann:9,Bob:5,Cat:3) 斷言 rank(P) 名字順序為 [Ann,Bob,Cat]，即依分數遞減排序；verify_round 1 exit code 0 通過"}, {"id": "AC2", "verdict": "cannot_verify", "reason": "合約指定驗證方法為 test_rank，但 test_rank.py 的測試資料 P 三人分數(3,9,5)互不相同，從未測試同分情境；verify_round 1 中 test_rank 通過只證明了分數排序，無法證明同分時依名字排序。rank.py:3-4 的實作邏輯雖從程式碼推論可滿足此要求（先依名字排序再做穩定排序依分數遞減），但這只是程式碼推論而非可重現的測試證據。", "fix": "在 test_rank.py 新增同分測試案例，例如 P2 = [{'name':'Bob','score':5},{'name':'Ann','score':5},{'name':'Cat','score':5}]，新增 test_rank_tie_breaks_by_name 斷言 rank(P2) 名字順序為 [Ann,Bob,Cat]，再執行 python -m unittest -v 確認通過"}, {"id": "AC3", "verdict": "pass", "evidence_kind": "command", "verify_round": 1, "evidence": "test_top 斷言 top(P,2) 回傳前兩名 [Ann,Bob]，且 len(top(P,10))==3（n=10大於人數3時回傳全部3筆）；verify_round 1 exit code 0 通過"}]}
```