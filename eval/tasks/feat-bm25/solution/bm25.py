import math
from collections import Counter

from tokens import tokenize


class BM25Index:
    def __init__(self, docs, k1=1.5, b=0.75):
        self.k1 = k1
        self.b = b
        self.tfs = [Counter(tokenize(d)) for d in docs]
        self.lens = [sum(tf.values()) for tf in self.tfs]
        self.n = len(docs)
        self.avgdl = (sum(self.lens) / self.n) if self.n else 0.0
        self.df = Counter()
        for tf in self.tfs:
            self.df.update(tf.keys())

    def idf(self, term):
        df = self.df.get(term, 0)
        return math.log(1 + (self.n - df + 0.5) / (df + 0.5))

    def score(self, query, doc_id):
        tf = self.tfs[doc_id]
        dl = self.lens[doc_id]
        norm = 1 - self.b + self.b * (dl / self.avgdl if self.avgdl else 0.0)
        total = 0.0
        for t in tokenize(query):
            f = tf.get(t, 0)
            if f:
                total += self.idf(t) * f * (self.k1 + 1) / (f + self.k1 * norm)
        return total

    def search(self, query, top_k=5):
        scored = [(i, self.score(query, i)) for i in range(self.n)]
        scored = [(i, s) for i, s in scored if s > 0]
        scored.sort(key=lambda x: (-x[1], x[0]))
        return scored[:top_k]
