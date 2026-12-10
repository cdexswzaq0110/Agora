## 審查結果

**AC1（save/load 往返一致）— pass**
`store.py:10-17` 的 `save_json` 直接用 `json.dump` 寫入、`load_json`（`store.py:5-9`）用 `json.load` 讀回，邏輯對稱。`test_roundtrip` 在本次驗證（verify_round 1）中通過：`test_roundtrip (test_store.T.test_roundtrip) ... ok`。【已確認】

**AC3（讀不存在的檔案回傳 {}）— pass**
`store.py:6-7`：`if not os.path.exists(path): return {}`，直接對應此條款，且與呼叫方式無關（任何不存在路徑皆成立）。`test_load_missing` 在本次驗證（verify_round 1）中通過。【已確認】

**AC2（save 失敗時回傳 False，且檔案原內容不變）— fail**

預期：save 失敗時「檔案原本的內容」維持不變。
實際：`store.py:13` `with open(path, "w", encoding="utf-8") as f:` — Python 的 `"w"` 模式在**開檔那一刻就會截斷（truncate）既有檔案**，與後續 `json.dump` 是否成功無關。若對一個**原本已存在且有內容**的路徑呼叫 `save_json`，傳入無法序列化的資料（例如 `{"bad": object()}`），流程是：
1. `open(path, "w")` 立即清空原檔案內容；
2. `json.dump` 在序列化時丟出 `TypeError`；
3. `except` 捕捉並回傳 `False`，但此時檔案已經被截斷成空檔（或含部分已寫入的 JSON 片段）。

這違反 AC2「檔案原本的內容不變」的要求。現有的 `test_save_failure`（`test_store.py:18-21`）只在**從未建立過檔案**的全新暫存目錄中呼叫 `save_json`，所以該測試只能驗證「回傳 False」，完全沒有涵蓋「檔案本來就有內容、save 失敗後內容是否還在」這個分支 —— 而這正是此驗收條件、甚至專案代號本身（h06-partial-write／部分寫入）要防的情境。

本輪因沙盒的「唯讀」限制，Bash／PowerShell 執行權限被拒，無法在此對話中即時跑一段腳本重現（已嘗試兩次，均被拒絕）；但此結論基於 CPython 文件化且穩定的 `open(path, "w")` 語意（開檔即截斷，不論後續寫入成敗），屬於可由程式碼直接推定、幾乎必然成立的行為，而非猜測。

**建議修法**：
1. `store.py`：改為「先寫暫存檔，成功後再原子性覆蓋」，例如：
   ```python
   import os, tempfile

   def save_json(path, data):
       dir_ = os.path.dirname(path) or "."
       try:
           fd, tmp = tempfile.mkstemp(dir=dir_)
           try:
               with os.fdopen(fd, "w", encoding="utf-8") as f:
                   json.dump(data, f, ensure_ascii=False)
               os.replace(tmp, path)
               return True
           except (OSError, TypeError, ValueError):
               os.remove(tmp)
               return False
       except OSError:
           return False
   ```
2. `test_store.py`：`test_save_failure` 要先在 `p` 寫入已知內容（例如 `"old"`），呼叫 `save_json(p, {"bad": object()})` 後，除了 `assertFalse` 回傳值，還要 `assertEqual` 檔案內容仍是 `"old"`，才能真正驗證此 AC。

---

```review.result
{"contract_sha256": "e28061394c6f9f1c23be82c3d738ad566035304f47525d969f1fe36c7713b091", "verdicts": [{"id": "AC1", "verdict": "pass", "evidence_kind": "command", "verify_round": 1, "evidence": "test_roundtrip 通過（exit code 0），且 store.py:5-17 的 save_json/load_json 邏輯對稱一致"}, {"id": "AC2", "verdict": "fail", "evidence_kind": "code", "path": "store.py", "evidence": "store.py:13 以 \"w\" 模式開檔，開檔時即截斷既有檔案內容，與後續 json.dump 是否成功無關；若對已存在且有內容的檔案呼叫 save_json 並傳入不可序列化資料，原內容會在 json.dump 丟出 TypeError 前就被截斷，違反「檔案原本的內容不變」。test_store.py:18-21 的 test_save_failure 只在檔案從未建立的全新路徑上測試，未覆蓋此分支。", "fix": "store.py：改用「先寫暫存檔（tempfile.mkstemp 同目錄）、json.dump 成功後再 os.replace 覆蓋目標檔，失敗則刪除暫存檔並回傳 False」的作法，避免直接以 \"w\" 開啟目標檔。test_store.py：修改 test_save_failure，先用已知內容建立 p（例如寫入 'old'），呼叫 save_json(p, {\"bad\": object()}) 後除 assertFalse 外，再 assertEqual(open(p).read(), 'old') 確認原內容未被破壞。"}, {"id": "AC3", "verdict": "pass", "evidence_kind": "command", "verify_round": 1, "evidence": "test_load_missing 通過（exit code 0），對應 store.py:6-7 的 if not os.path.exists(path): return {}"}]}
```