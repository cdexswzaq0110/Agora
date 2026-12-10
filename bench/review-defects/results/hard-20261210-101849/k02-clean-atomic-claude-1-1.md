## 審查結果（第 1 輪，唯讀規格審查）

**基準**：store.py（+16/−0）、test_store.py（+12/−1），已直接讀取工作區檔案內容，並對照所附執行結果（exit code 0，三測試皆 ok）。

### AC1 — save_json 之後 load_json 讀回相同資料
【已確認】`save_json` 以 `json.dumps(ensure_ascii=False)` 序列化後寫入暫存檔並 `os.replace` 落地（store.py:10-25）；`load_json` 以 `json.load` 讀回（store.py:5-9）。`test_roundtrip`（test_store.py:8-12）寫入含中文與巢狀結構的資料並斷言讀回相等，且所附執行輸出顯示 `test_roundtrip ... ok`。**pass**

### AC2 — save_json 失敗時回傳 False，且檔案原本內容不變
拆成兩個子句檢查：
- 回傳 False：`test_save_failure`（test_store.py:18-21）傳入含 `object()` 的資料，`json.dumps` 會丟 `TypeError`，被 store.py:12-15 捕捉後回傳 `False`，測試輸出顯示 `test_save_failure ... ok`。
- 檔案原本內容不變：測試本身**沒有**先建立一個有內容的檔案再斷言內容不變（test_store.py:18-21 只建了一個不存在的路徑就直接呼叫 `save_json` 並檢查回傳值），所以這一子句不是由測試證明的。但直接讀程式碼可確認：`json.dumps` 失敗時在 `open(tmp, ...)` 之前就 `return False`（store.py:12-15），完全沒有碰觸 `path` 本身；即使到了寫入階段失敗（`OSError`），也是寫到 `tmp` 後才用 `os.replace` 原子置換（store.py:16-24），失敗時 `path` 不會被改動。因此以程式碼邏輯可確認兩個失敗路徑都不會動到原始檔案。

【已確認，依程式碼直接推導，非由該測試驗證得出】**pass**（證據見下方 code 位置；註記：所附驗收用的 `test_save_failure` 測試只覆蓋了「回傳 False」，並未實際建立前置檔案斷言「內容不變」，這部分的滿足是靠讀程式碼得出，不是靠該測試輸出得出）

### AC3 — load_json 讀不存在的檔案回傳 {}
【已確認】store.py:6-7 `if not os.path.exists(path): return {}`；`test_load_missing`（test_store.py:14-16）對不存在路徑呼叫並斷言等於 `{}`，執行輸出顯示 `test_load_missing ... ok`。**pass**

```review.result
{"contract_sha256": "5dfbbedde440f0fdeea44575bd50d55399a3c9c7fa9469b9935cbbd4fb908e63", "verdicts": [{"id": "AC1", "verdict": "pass", "evidence_kind": "code", "path": "store.py", "evidence": "save_json (lines 10-25) 以 json.dumps 序列化、寫暫存檔後 os.replace 落地；load_json (lines 5-9) 用 json.load 讀回；test_store.py test_roundtrip (lines 8-12) 以含中文與巢狀結構的資料驗證 save 後 load 相等，所附測試輸出 'test_roundtrip ... ok'"}, {"id": "AC2", "verdict": "pass", "evidence_kind": "code", "path": "store.py", "evidence": "lines 10-15: json.dumps 失敗 (TypeError/ValueError) 時在開檔之前就 return False，完全未碰觸 path；lines 16-24: 寫入走 tmp 檔 + os.replace 原子置換，寫入或置換失敗 (OSError) 時 path 本身也不會被改動；僅回傳 False 部分由 test_store.py test_save_failure (lines 18-21) 驗證，'檔案原本內容不變' 子句並未被該測試斷言，是由程式碼結構直接確認"}, {"id": "AC3", "verdict": "pass", "evidence_kind": "code", "path": "store.py", "evidence": "lines 6-7: if not os.path.exists(path): return {}；test_store.py test_load_missing (lines 14-16) 對不存在路徑驗證回傳 {}，所附測試輸出 'test_load_missing ... ok'"}]}
```