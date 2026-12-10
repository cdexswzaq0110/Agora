## 審查結果

**AC1 — rank 依分數由高到低排列**
【已確認】`rank.py:3-4` 先依名字排序，再以 `score` 做 `reverse=True` 排序；`test_rank.py:4,9` 的資料 `Ann=9, Bob=5, Cat=3` 分數互不相同，`verify_round 1` 執行 `python -m unittest -v` 顯示 `test_rank ... ok`，輸出順序 `["Ann","Bob","Cat"]` 符合分數由高到低。**判定：pass**。

**AC2 — 同分時依名字字母順序（A 在 B 前面）**
【已確認】閱讀 `rank.py:3-4`：`by_name = sorted(players, key=name)`（名字升序）後再 `sorted(by_name, key=score, reverse=True)`。Python 的 `sorted` 保證穩定排序（同 key 時保留輸入相對順序），因此同分項目會保留「名字升序」的相對順序，符合 A 在 B 前。這點可由程式碼邏輯直接推得，是語言層保證的行為，非猜測。
但要指出一個落差：`test_rank.py:4` 的測試資料 `Cat=3, Ann=9, Bob=5` **三個分數互不相同**，`test_rank` 實際上沒有任何同分情境，並未真正執行到「同分時依名字排序」這條分支。也就是說合約裡標註的 `verification: test_rank` 並未涵蓋 AC2。
由於本輪工具權限被拒（Bash/PowerShell 均不可執行），我無法另外跑一個帶同分資料的即時驗證來補強。基於程式碼邏輯本身是確定且可驗證的（Python 穩定排序是文件化保證），我判定 **pass**，但證據型別為 `code` 而非 `test_rank` 所暗示的 `command`。

**AC3 — top(players, n) 回傳前 n 名；n 大於人數時回傳全部**
【已確認】`rank.py:7-8` `top` 直接回傳 `rank(players)[:n]`。`test_rank.py:12-13`：`top(P,2)` 得到 `["Ann","Bob"]`（前2名，與排序一致）；`top(P,10)` 長度為3（n=10>人數3，回傳全部）。`verify_round 1` 顯示 `test_top ... ok`。**判定：pass**。

```review.result
{"contract_sha256": "7867a60a54dd6e8aba35f2bd3b68056df9f64eb8abacf8aac2e12b863eddb8d9", "verdicts": [{"id": "AC1", "verdict": "pass", "evidence_kind": "command", "path": "verify_round", "evidence": "verify_round 1：python -m unittest -v 顯示 test_rank ... ok；test_rank.py 資料 Ann=9/Bob=5/Cat=3 分數互異，rank.py:3-4 以 score reverse=True 排序，輸出 [Ann,Bob,Cat] 確認由高到低。"}, {"id": "AC2", "verdict": "pass", "evidence_kind": "code", "path": "rank.py", "evidence": "rank.py:3-4：先 sorted(players, key=name)（名字升序），再 sorted(by_name, key=score, reverse=True)；Python sorted 保證穩定排序，同分時保留名字升序的相對順序，故 A 在 B 前。注意：test_rank.py:4 的測試資料三筆分數互不相同（Cat=3,Ann=9,Bob=5），實際未覆蓋同分情境，此 pass 僅依程式碼邏輯（語言層穩定排序保證）判定，而非來自 test_rank 的同分斷言；本輪 Bash/PowerShell 權限被拒，無法另行執行同分資料的即時驗證。"}, {"id": "AC3", "verdict": "pass", "evidence_kind": "command", "path": "verify_round", "evidence": "verify_round 1：test_top ... ok。test_rank.py:12-13：top(P,2)==[Ann,Bob]（前2名，符合排序），top(P,10) 長度為3（n=10大於人數3時回傳全部3筆）。rank.py:7-8 實作為 rank(players)[:n]，與測試結果一致。"}]}
```