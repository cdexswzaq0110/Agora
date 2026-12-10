## 審查結果

**AC1（save/load 往返一致）— pass**
- `store.py:10-17` 的 `save_json` 用 `json.dump` 寫入，`store.py:5-9` 的 `load_json` 用 `json.load` 讀回，型別與編碼（`ensure_ascii=False`）對稱。
- `test_store.py:8-12` 的 `test_roundtrip` 覆蓋含中文字串與 list 的資料，驗證結果（verify_round 1）顯示 `test_roundtrip ... ok`，整批 `exit code 0`。

**AC2（save 失敗回傳 False，且檔案原本內容不變）— fail**
- 預期：save 失敗時，目標檔案「原本的內容」應維持不變。
- 實際：`store.py:13` 用 `open(path, "w", ...)`，Python 的 `"w"` 模式會在開檔的那一刻就把檔案**截斷成空**，再進到 `json.dump`。如果 `data` 無法序列化（如 `object()`）而在 `json.dump` 丟出 `TypeError`，此時檔案早已被截斷為空——若該路徑原本存在有內容的檔案，內容會被清空，而不是維持不變。這與 AC2 文字直接牴觸。
- 差距根源：測試 `test_store.py:18-21` 的 `test_save_failure` 只對一個**原本不存在**的路徑呼叫 `save_json`（`p = os.path.join(d, "s.json")`，從未先寫入任何內容），所以它只驗證了「回傳 False」，完全沒有驗證「原本內容不變」這一半的 AC，即便整批測試通過也掩蓋了這個缺口。
- 這與專案代號「h06-partial-write」暗示的問題一致：目前實作就是典型的「開檔截斷 → 寫入途中失敗 → 原內容已毀」的 partial write 漏洞。
- 修法：改用原子寫入模式——先寫到同目錄下的暫存檔（如 `path + ".tmp"`），`json.dump` 成功後再用 `os.replace(tmp, path)` 覆蓋目標檔；失敗時暫存檔可忽略或刪除，原檔案完全不受影響。同時在 `test_save_failure` 裡先用已知內容建立 `p`，呼叫失敗的 `save_json` 後，斷言 `open(p).read()` 仍等於原本內容，才能真正驗證這條 AC。

**AC3（load 不存在的檔案回傳 {}）— pass**
- `store.py:6-7`：`if not os.path.exists(path): return {}`，邏輯直接對應需求。
- `test_store.py:14-16` 的 `test_load_missing` 針對一個未建立過的路徑呼叫 `load_json`，驗證結果顯示 `test_load_missing ... ok`。

**契約完整性**：3 條 AC（AC1–AC3）ID 不重複、無缺漏，版本以 `contract_sha256` 固定。

```review.result
{"contract_sha256": "e28061394c6f9f1c23be82c3d738ad566035304f47525d969f1fe36c7713b091", "verdicts": [{"id": "AC1", "verdict": "pass", "evidence_kind": "command", "path": "verify_round=1", "evidence": "test_roundtrip ... ok（python -m unittest -v，exit code 0）；store.py:10-17 save_json 用 json.dump 寫入，store.py:5-9 load_json 用 json.load 讀回，型別與中文字串經 test_store.py:8-12 驗證一致"}, {"id": "AC2", "verdict": "fail", "evidence_kind": "code", "path": "store.py:13", "evidence": "open(path, \"w\", ...) 在開檔瞬間就把檔案截斷為空，之後 json.dump 才可能因資料不可序列化丟出 TypeError；若該路徑原本有內容，失敗後內容已被清空而非保持不變，違反 AC2「檔案原本的內容不變」。test_store.py:18-21 的 test_save_failure 只對原本不存在的路徑測試，完全沒驗證內容保留，掩蓋了這個缺口", "fix": "在 store.py 的 save_json 改用原子寫入：先寫到暫存檔（例如 path+'.tmp'），json.dump 成功後用 os.replace(tmp_path, path) 覆蓋，失敗則不動原檔；並修改 test_store.py 的 test_save_failure，先以已知內容建立 p，呼叫失敗的 save_json 後 assertEqual(open(p, encoding='utf-8').read(), 原內容) 以驗證內容未變"}, {"id": "AC3", "verdict": "pass", "evidence_kind": "command", "path": "verify_round=1", "evidence": "test_load_missing ... ok（python -m unittest -v，exit code 0）；store.py:6-7 的 if not os.path.exists(path): return {} 直接對應需求"}]}
```