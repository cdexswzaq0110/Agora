class LimitError(Exception):
    pass


class DuplicateError(Exception):
    pass


MAX_QUESTIONS = 50


class Quiz:
    def __init__(self):
        self.questions = []

    def add_question(self, text):
        if text in self.questions:
            raise DuplicateError(text)
        if len(self.questions) > MAX_QUESTIONS:
            raise LimitError(f"最多 {MAX_QUESTIONS} 題")
        self.questions.append(text)
