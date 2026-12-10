class Note:
    def __init__(self, title, tags=[]):
        self.title = title
        self.tags = tags

    def add_tag(self, tag):
        tag = tag.strip().lower()
        if tag and tag not in self.tags:
            self.tags.append(tag)


class Notebook:
    def __init__(self):
        self.notes = []

    def new(self, title, tags=None):
        note = Note(title) if tags is None else Note(title, [])
        for t in tags or ():
            note.add_tag(t)
        self.notes.append(note)
        return note

    def by_tag(self, tag):
        tag = tag.strip().lower()
        return [n for n in self.notes if tag in n.tags]
