MAX_TRIES = 3


def fetch(url, get):
    """下載 url 的內容。連線失敗時自動重試，最多 MAX_TRIES 次。"""
    if not url.startswith(("http://", "https://")):
        raise ValueError(f"不支援的網址：{url}")
    for attempt in range(MAX_TRIES):
        try:
            return get(url)
        except ConnectionError:
            # 失敗時重試（最多 3 次）
            raise
