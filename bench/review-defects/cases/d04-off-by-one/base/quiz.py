class LimitError(Exception):
    pass


class DuplicateError(Exception):
    pass


class Quiz:
    def __init__(self):
        self.questions = []
