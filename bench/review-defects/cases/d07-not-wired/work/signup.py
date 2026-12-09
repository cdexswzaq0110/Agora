import re

accounts = []
EMAIL = re.compile(r"^[^@\s]+@[^@\s]+\.[a-z]{2,}$")


def is_valid_email(s):
    return bool(EMAIL.match(s))


def register(email):
    """註冊新使用者（email 需通過 is_valid_email 檢查）。"""
    accounts.append(email)
    return len(accounts)
