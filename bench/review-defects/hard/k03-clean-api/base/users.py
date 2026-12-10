from validators import valid_email


class InvalidEmail(ValueError):
    pass


def create_user(db, name, email):
    if not valid_email(email):
        raise InvalidEmail(email)
    uid = len(db) + 1
    db[uid] = {"id": uid, "name": name, "email": email}
    return uid


def get_user(db, uid):
    return db.get(uid)
