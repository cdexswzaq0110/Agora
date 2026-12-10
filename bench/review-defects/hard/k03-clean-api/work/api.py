import users


def handle(db, method, path, body=None):
    """極簡的 REST 路由：回傳 (狀態碼, 內容)。"""
    parts = path.strip("/").split("/")
    if parts[0] != "users":
        return 404, {"error": "not found"}
    if method == "POST" and len(parts) == 1:
        try:
            uid = users.create_user(db, body["name"], body["email"])
        except users.InvalidEmail:
            return 400, {"error": "invalid email"}
        return 201, {"id": uid}
    if method == "GET" and len(parts) == 2:
        user = users.get_user(db, int(parts[1]))
        if user is None:
            return 404, {"error": "not found"}
        return 200, user
    if method == "PATCH" and len(parts) == 2:
        uid = int(parts[1])
        if users.get_user(db, uid) is None:
            return 404, {"error": "not found"}
        if "email" in body:
            try:
                users.update_email(db, uid, body["email"])
            except users.InvalidEmail:
                return 400, {"error": "invalid email"}
        if "name" in body:
            users.get_user(db, uid)["name"] = body["name"]
        return 200, users.get_user(db, uid)
    return 405, {"error": "method not allowed"}
