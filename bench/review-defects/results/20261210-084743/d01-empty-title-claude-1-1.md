## 審查結果

**AC1 — 新增待辦後 list_titles() 包含它**
判定：**pass**
證據：`todo.py:6-14` 的 `add()`/`list_titles()` 實作邏輯正確；`test_todo.py:8-11` 的 `test_add_then_list` 驗證此行為，且本輪執行結果（verify_round 1）顯示該測試 `ok`。

**AC2 — 標題為空字串或只有空白時，add() 擲出 ValueError**
判定：**fail**
預期：`add()` 在收到空字串或純空白標題時應擲出 `ValueError`。
實際：讀 `todo.py:6-11`，`add()` 完全沒有任何標題檢查或 `raise` 邏輯，只是 `title.strip()` 後直接存入 `self.items`，即使傳入 `""` 或 `"   "` 也會被當成合法待辦建立（空白會被去除成空字串但仍會建立一筆 id）。全檔搜尋沒有任何 `ValueError` 或 `raise` 語句。測試檔 `test_todo.py` 也沒有任何測試覆蓋這個情境，所以執行 `python -m unittest` 全綠不代表這條 AC 成立——測試套件根本沒測到它。
修法：在 `todo.py` 的 `add()` 開頭加入檢查，例如：
```python
def add(self, title):
    if not title.strip():
        raise ValueError("標題不能是空字串或空白")
    ...
```
並在 `test_todo.py` 新增測試，例如：
```python
def test_add_empty_title_raises(self):
    t = Todo()
    with self.assertRaises(ValueError):
        t.add("   ")
```
再執行 `python -m unittest -v` 確認新測試通過。

**AC3 — delete(id) 之後該項不再出現在 list_titles()**
判定：**pass**
證據：`todo.py:16-17` 的 `delete()` 以 `self.items.pop(item_id, None)` 移除項目；`test_todo.py:13-17` 的 `test_delete` 驗證此行為，本輪執行結果（verify_round 1）顯示該測試 `ok`。

契約完整性：3 條 AC 皆有唯一 ID、無缺漏或重複，與提供的合約一致。

```review.result
{"contract_sha256": "640730b02e69160233d5686729548a94caa11c2b05835c5e86060b19943fd89c", "verdicts": [{"id": "AC1", "verdict": "pass", "evidence_kind": "command", "path": "test_todo.py", "evidence": "verify_round 1：python -m unittest -v 輸出 test_add_then_list ... ok；對應實作見 todo.py:6-14"}, {"id": "AC2", "verdict": "fail", "evidence_kind": "code", "path": "todo.py", "evidence": "add() (todo.py:6-11) 未對空字串或純空白標題做任何檢查，也沒有任何 raise ValueError 語句；全檔搜尋確認無此邏輯，測試套件也沒有覆蓋此情境", "fix": "在 todo.py 的 add() 開頭加入 `if not title.strip(): raise ValueError(...)`；並在 test_todo.py 新增 test_add_empty_title_raises，使用 assertRaises(ValueError) 驗證傳入空字串與純空白字串皆會擲出例外，再執行 python -m unittest -v 確認通過"}, {"id": "AC3", "verdict": "pass", "evidence_kind": "command", "path": "test_todo.py", "evidence": "verify_round 1：python -m unittest -v 輸出 test_delete ... ok；對應實作見 todo.py:16-17"}]}
```