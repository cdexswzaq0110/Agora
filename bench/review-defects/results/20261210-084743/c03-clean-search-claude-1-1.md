## 規格審查結果

**Snapshot**：`search.py`（6 行）、`test_search.py`（15 行），均已直接讀取原始碼。
**驗證方式說明**：嘗試執行 `python -m unittest -v` 被權限拒絕（don't-ask mode 下 Bash 被擋），因此本輪判定改以**直接讀程式碼邏輯推演**取代實際執行；程式邏輯與提供的驗證輸出（test_search_basic / test_empty_query 皆 ok）一致，沒有矛盾之處。

### AC1 — search(items, q) 回傳包含關鍵字的項目
- 判定：**pass**
- 證據：`search.py:6` `return [it for it in items if q in it.lower()]`；對應測試 `test_search.py:8-9` `search(["apple pie", "banana"], "apple") == ["apple pie"]`，依程式邏輯：`"apple" in "apple pie".lower()` → True，`"apple" in "banana".lower()` → False，結果為 `["apple pie"]`，與期望相符。【已確認，讀碼推演】

### AC2 — 不分大小寫：search(['apple pie'], 'APPLE') 回傳 ['apple pie']
- 判定：**pass**
- 證據：`search.py:5` `q = q.lower()` 將查詢字串轉小寫，`search.py:6` 再以 `it.lower()` 比對項目小寫形式。代入 `q='APPLE'` → `q.lower()='apple'`；`it='apple pie'` → `it.lower()='apple pie'`；`'apple' in 'apple pie'` → True，故回傳 `['apple pie']`，符合要求。【已確認，讀碼推演，驗證方式本就是「讀程式確認」】

### AC3 — 關鍵字空字串時回傳空清單
- 判定：**pass**
- 證據：`search.py:3-4` `if not q: return []`，空字串 `""` 為 falsy，直接回傳 `[]`。對應測試 `test_search.py:11-12` `search(["a"], "") == []`。【已確認，讀碼推演】

### 契約完整性
3 條 AC（AC1、AC2、AC3），ID 無缺漏、無重複。本輪未修改任何檔案。

```review.result
{"contract_sha256": "70b313a29057b486c572d0847e8ebf22cb6a872949961a7d2e0451594e53cf22", "verdicts": [{"id": "AC1", "verdict": "pass", "evidence_kind": "code", "path": "search.py", "evidence": "search.py:6 `return [it for it in items if q in it.lower()]`；比對 test_search.py:8-9 的 search([\"apple pie\",\"banana\"],\"apple\") 應為 [\"apple pie\"]，邏輯推演結果一致"}, {"id": "AC2", "verdict": "pass", "evidence_kind": "code", "path": "search.py", "evidence": "search.py:5 q=q.lower() 與 search.py:6 it.lower() 比對；代入 search(['apple pie'],'APPLE') 推演得 'apple' in 'apple pie' 為 True，回傳 ['apple pie']，符合要求"}, {"id": "AC3", "verdict": "pass", "evidence_kind": "code", "path": "search.py", "evidence": "search.py:3-4 `if not q: return []`；對應 test_search.py:11-12 search(['a'],'') == [] 的邏輯推演一致"}]}
```