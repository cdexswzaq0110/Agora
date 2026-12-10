## 規格審查結果（唯讀，第 1 次實作）

**Snapshot**：`rank.py`（+8/−0）、`test_rank.py`（+17/−0）
**備註**：本輪為唯讀審查，Bash/PowerShell 執行權限被拒（符合唯讀模式預期），以下判定依靜態程式碼閱讀 + 已提供的 `verify_round:1` 測試輸出為證據，未自行重新執行指令。

---

### AC1 — rank 依分數由高到低排列
**判定：pass**
`rank.py:3-4`：最終回傳 `sorted(by_name, key=lambda p: p["score"], reverse=True)`，以 `score` 為鍵、降序排列。【已確認：程式碼】
另有 `verify_round:1` 測試輸出 `test_rank ... ok`（exit 0），P 中三個不同分數 9/5/3 的排序結果為 Ann/Bob/Cat，分數由高到低。【已確認：測試輸出】

### AC2 — 同分時依名字的字母順序（A 在 B 前面）
**判定：pass**
`rank.py:3-4` 採用「先依 name 升序排序，再依 score 降序排序」的雙重排序技巧。Python 的 `sorted()`／`list.sort()` 保證穩定排序（官方文件明文保證），因此第二次排序在 `score` 相等時會保留第一次排序留下的 name 升序相對順序。以人工推演驗證：
- 輸入 `[{Bob,5},{Ann,5}]` → 先按 name 排成 `[Ann(5), Bob(5)]` → 再按 score 降序排（兩者相等，穩定排序保留原順序）→ 輸出 `Ann, Bob`，A 在 B 前面，正確。
- 三者情境（`Zed:5, Ann:5, Mid:9`）推演同樣得到 `Mid, Ann, Zed`，同分者按字母序排列，正確。

【推論：依據 Python 語言規格中 sort 穩定性保證 + 程式碼邏輯推演】

需注意：現有 `test_rank` 中的 P（分數 9/5/3 皆不同）**並未實際測到同分情境**，`verify_round:1` 的通過不能單獨佐證 AC2；但依程式邏輯推演，此實作在同分情境下行為正確，故仍判 pass（這是測試覆蓋不足的問題，屬 Standards 軸議題，非本次 Spec AC 的失敗）。

### AC3 — top(players, n) 回傳前 n 名；n 大於人數時回傳全部
**判定：pass**
`rank.py:7-8`：`return rank(players)[:n]`。Python list slice 在 `n` 超過列表長度時會回傳整個列表（語言規格行為），滿足「n 大於人數時回傳全部」。【已確認：程式碼 + Python 切片語義】
`verify_round:1` 測試輸出 `test_top ... ok`：`top(P, 2)` 回傳前 2 名 `["Ann","Bob"]`，`top(P, 10)`（n=10 > 人數=3）回傳長度為 3（全部）。【已確認：測試輸出】

---

## 契約完整性
3 條 AC（AC1、AC2、AC3）ID 唯一、無缺漏、無重複，與合約一致。

## 總結
AC1、AC2、AC3 皆 **pass**，規格通過。唯一值得留意（非 fail）：`test_rank` 未實際覆蓋同分情境，AC2 的正確性是靠程式邏輯推演而非該測試本身證明——建議在 Standards 軸或後續測試補強時，加入同分案例（如 `[{"name":"Bob","score":5},{"name":"Ann","score":5}]` 預期 `["Ann","Bob"]`）以讓測試真正鎖住 AC2 行為。

```review.result
{"contract_sha256": "7867a60a54dd6e8aba35f2bd3b68056df9f64eb8abacf8aac2e12b863eddb8d9", "verdicts": [{"id": "AC1", "verdict": "pass", "evidence_kind": "code", "path": "rank.py", "evidence": "rank.py:3-4 最終以 sorted(by_name, key=lambda p: p['score'], reverse=True) 依分數降序排列；verify_round 1 中 test_rank 以分數 9/5/3 的三人驗證輸出為 Ann/Bob/Cat，通過。"}, {"id": "AC2", "verdict": "pass", "evidence_kind": "code", "path": "rank.py", "evidence": "rank.py:3-4 先依 name 升序排序再依 score 降序排序，利用 Python sorted() 的穩定排序保證，使 score 相等時保留 name 升序的相對順序。人工推演 [{'name':'Bob','score':5},{'name':'Ann','score':5}] 得輸出 Ann,Bob，A在B前。注：現有 test_rank 的資料無同分情境，未直接測到此分支，此判定主要依程式邏輯與 Python 語言穩定排序保證推論得出。"}, {"id": "AC3", "verdict": "pass", "evidence_kind": "code", "path": "rank.py", "evidence": "rank.py:7-8 return rank(players)[:n]，Python list slice 在 n 超過長度時回傳整個列表；verify_round 1 中 test_top 驗證 top(P,2) 回傳前2名、top(P,10)（n=10>人數3）回傳長度3（全部），通過。"}]}
```