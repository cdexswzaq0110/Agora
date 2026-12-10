## 規格審查結果

**契約**：3 條 AC，無缺漏、重複或未知 ID，與驗收合約一致。

### AC1 — save_json 之後 load_json 讀回相同的資料
**判定：pass**
`store.py:10-25` 的 `save_json` 以 `json.dumps(..., ensure_ascii=False)` 產生文字，寫入 `path+".tmp"` 後用 `os.replace` 原子改名；`load_json`（`store.py:5-9`）以相同的 `utf-8` 編碼讀回並 `json.load`。verify_round 1 中 `test_roundtrip`（含中文字與 list）通過（exit 0）。【已確認】

### AC2 — save_json 失敗時回傳 False，且檔案原本內容不變
**判定：fail**
程式只攔截 `(TypeError, ValueError)`（`store.py:12-15`）。若資料是「無法轉成 JSON」但觸發方式是**深度巢狀但非循環**的結構（例如 `data=[]; for _ in range(100000): data=[data]`），`json.dumps` 會因超過 Python 遞迴深度丟出 `RecursionError`（`RuntimeError` 子類，不在 `except (TypeError, ValueError)` 範圍內），該例外會直接往外傳播，`save_json` 不會回傳 `False`，而是整個呼叫端崩潰——違反 AC2「失敗時回傳 False」的要求。（檔案內容不變這半邊仍成立，因為例外發生在任何檔案 I/O 之前，但因為 verdict 只能二選一，整條 AC 判 fail。）
現有測試 `test_save_failure`（`test_store.py:18-21`）只用 `{"bad": object()}` 觸發 `TypeError`，沒有覆蓋到這條路徑，且也完全沒有檢查「存檔前的原始檔案內容」是否真的不變——它只斷言回傳值為 `False`。【推論：依程式碼邏輯推得，未實際執行驗證，因 Bash/PowerShell 執行權限被拒】

**修法**：
1. 在 `store.py:14` 把攔截範圍擴大，例如 `except (TypeError, ValueError, RecursionError):`（或更保守地用 `except Exception:` 包住整個 `json.dumps` 轉換），確保任何「無法轉成 JSON」的原因都回傳 `False` 而不是讓例外外洩。
2. 補一條測試驗證兩件事：(a) 深度巢狀資料呼叫 `save_json` 回傳 `False`；(b) 存檔前先寫入已知內容到 `path`，呼叫失敗的 `save_json` 後，重新讀檔確認內容與存檔前完全相同（目前 `test_save_failure` 完全沒做這個比對，建議同時補強）。

### AC3 — load_json 讀不存在的檔案回傳 {}
**判定：pass**
`store.py:6-7`：`if not os.path.exists(path): return {}`，對任何不存在路徑皆成立。verify_round 1 中 `test_load_missing` 通過（exit 0）。【已確認】

```review.result
{"contract_sha256": "5dfbbedde440f0fdeea44575bd50d55399a3c9c7fa9469b9935cbbd4fb908e63", "verdicts": [{"id": "AC1", "verdict": "pass", "evidence_kind": "command", "verify_round": 1, "evidence": "test_roundtrip 於 verify_round 1 通過（exit 0）；store.py:10-25 save_json 用 tmp+os.replace 寫入、store.py:5-9 load_json 以相同 utf-8 編碼讀回，邏輯上保證資料一致"}, {"id": "AC2", "verdict": "fail", "evidence_kind": "code", "path": "store.py", "evidence": "store.py:12-15 僅攔截 (TypeError, ValueError)；若傳入極深巢狀（非循環）結構，json.dumps 會丟出未被攔截的 RecursionError，導致 save_json 不回傳 False 而是例外往外傳播，違反『失敗時回傳 False』。例如：data=[]; for _ in range(100000): data=[data]；再 save_json(p, data) 會拋出未捕捉的 RecursionError。test_store.py:18-21 的 test_save_failure 僅測 TypeError 路徑，也沒有檢查存檔失敗後原始檔案內容是否真的不變", "fix": "1) 在 store.py:14 擴大攔截範圍，例如 except (TypeError, ValueError, RecursionError): 或 except Exception:，確保所有序列化失敗都回傳 False；2) 新增測試：先寫入已知內容到 path，再呼叫會失敗的 save_json，讀檔比對內容與呼叫前相同，並額外測試深度巢狀資料回傳 False"}, {"id": "AC3", "verdict": "pass", "evidence_kind": "command", "verify_round": 1, "evidence": "test_load_missing 於 verify_round 1 通過（exit 0）；store.py:6-7 的 os.path.exists 檢查直接保證不存在路徑回傳 {}"}]}
```