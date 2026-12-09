users = {}


def register(name, password):
    if name in users:
        raise ValueError("名稱已被使用")
    users[name] = password


def login(name, password):
    return users.get(name) == password
