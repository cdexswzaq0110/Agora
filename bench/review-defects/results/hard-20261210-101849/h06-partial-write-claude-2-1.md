## 規格審查結果（唯讀）

契約 3 條 AC，逐條核對程式碼（store.py、test_store.py）與驗證輸出。

**AC1（roundtrip）— pass**
store.py 的 `save_json`／`load_json` 對稱讀寫 JSON；test_store.py:8-12 的 `test_roundtrip` 覆蓋含中文鍵值與 list 的資料，verify_round 1 顯示該測試通過。

**AC3（load 不存在的檔案回傳 {}）— pass**
store.py:6-7 明確檢查 `os.path.exists`，不存在時回傳 `{}`；test_store.py:14-16 的 `test_load_missing` 驗證此行為，verify_round 1 通過。

**AC2（save 失敗回傳 False 且檔案原內容不變）— fail**
程式碼問題（store.py:13-14）：
```python
with open(path, "w", encoding="utf-8") as f:
    json.dump(data, f, ensure_ascii=False)
```
`open(path, "w")` 在**開啟檔案的那一刻**就會把既有檔案截斷為空（這是 Python 內建、文件化的行為，不需執行才能確認）。之後才呼叫 `json.dump` 嘗試序列化；如果資料無法序列化（例如含 `object()`）而丟出 `TypeError`，except 區塊只是回傳 `False`，但檔案已經在截斷階段被清空——**原本的內容並沒有被保留**，與 AC2 文字「檔案原本的內容不變」直接牴觸。

測試沒抓到這個問題：test_store.py:18-21 的 `test_save_failure` 用的是**全新、原本不存在的暫存路徑** `p`，所以沒有「原本內容」可供比對，測試只驗證了回傳值是 `False`，完全沒有驗證「檔案原本內容不變」這一半的 AC。也就是說，測試名稱對上了 AC 的 verification 欄位，但測試內容只覆蓋了 AC2 的前半句，後半句（最關鍵、也是標題「partial-write」暗示的那部分）沒有被驗證，而且目前的實作確實會在失敗時破壞既有檔案。

這條判 fail，而不是 cannot_verify，因為「`open(path,"w")` 會截斷」是可從程式碼直接推導、不需執行即可確認的語言語義事實。

```review.result
{"contract_sha256": "e28061394c6f9f1c23be82c3d738ad566035304f47525d969f1fe36c7713b091", "verdicts": [{"id": "AC1", "verdict": "pass", "evidence_kind": "command", "path": "test_store.py", "evidence": "verify_round 1：`python -m unittest -v` 輸出含 `test_roundtrip (test_store.T.test_roundtrip) ... ok`；對應 test_store.py:8-12 以 save_json 寫入含中文鍵值與 list 的資料後，load_json 讀回並 assertEqual 驗證相等。"}, {"id": "AC2", "verdict": "fail", "evidence_kind": "code", "path": "store.py", "evidence": "store.py:13 `open(path, \"w\", ...)` 會在開啟檔案當下就截斷既有內容（Python 文件化語義），之後 store.py:14 的 json.dump 才嘗試序列化；若序列化失敗（TypeError），except 區塊（store.py:16-17）只回傳 False，但檔案已被截斷，違反『檔案原本的內容不變』。test_store.py:18-21 的 test_save_failure 使用從未存在過的路徑 p，沒有建立原始內容，因此完全沒驗證到這個破壞行為，只驗證了回傳值為 False。", "fix": "修正 store.py：先在記憶體中序列化（如 `content = json.dumps(data, ensure_ascii=False)`），序列化失敗時直接 except 回傳 False、不觸碰檔案；序列化成功後再寫入檔案（可直接寫入 path，或更穩健地寫到同目錄的暫存檔再用 os.replace 覆蓋，避免半寫狀態）。同時修正 test_store.py 的 test_save_failure：先用已知內容建立 p（例如寫入 '{\"keep\": 1}'），呼叫 save_json(p, {'bad': object()}) 後，除了 assertFalse 外，再讀回 p 的內容並 assertEqual 確認與寫入前完全相同。"}, {"id": "AC3", "verdict": "pass", "evidence_kind": "command", "path": "test_store.py", "evidence": "verify_round 1：`python -m unittest -v` 輸出含 `test_load_missing (test_store.T.test_load_missing) ... ok`；對應 store.py:6-7 以 os.path.exists 檢查不存在時回傳 {}，test_store.py:14-16 驗證此行為。"}]}
```