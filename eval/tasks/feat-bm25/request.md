在 bm25.py 實作 BM25 檢索（只用標準函式庫），分詞一律用現有的 tokens.tokenize。

class BM25Index:
- `BM25Index(docs, k1=1.5, b=0.75)`：docs 是字串 list，文件編號就是 list 的索引。
- `score(query, doc_id) -> float`
- `search(query, top_k=5) -> list[tuple[int, float]]`：依分數由高到低，同分時文件編號小的在前；分數為 0 的文件不列出；最多 top_k 筆。docs 是空 list 時回傳 []。

公式（照這個算，測試會比對數值）：
- N = 文件數；df(t) = 含有詞 t 的文件數；idf(t) = ln(1 + (N - df(t) + 0.5) / (df(t) + 0.5))
- |d| = 文件 d 的詞數；avgdl = 所有文件詞數的平均
- score(q, d) = 對 query 的每一個詞 t（query 裡重複的詞各算一次）加總
  idf(t) × tf(t, d) × (k1 + 1) / (tf(t, d) + k1 × (1 − b + b × |d| / avgdl))
- 文件裡沒有的詞 tf = 0，貢獻 0。

驗證指令：python -m pytest -q
