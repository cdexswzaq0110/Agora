class Todo:
    def __init__(self):
        self.items = {}
        self.next_id = 1

    def add(self, title):
        """新增一筆待辦，回傳 id。"""
        if not title.strip():
            raise ValueError("標題不能為空")
        item_id = self.next_id
        self.items[item_id] = title.strip()
        self.next_id += 1
        return item_id

    def list_titles(self):
        return [self.items[k] for k in sorted(self.items)]

    def delete(self, item_id):
        self.items.pop(item_id, None)
