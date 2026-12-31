"""In-memory stand-in for api.getbring.com with just the endpoints the bridge uses."""

from __future__ import annotations

import uuid

from aiohttp import web

HOME, WG = str(uuid.uuid4()), str(uuid.uuid4())
INVITE = str(uuid.uuid4())
PASSWORD = "geheim"


class FakeBring:
    def __init__(self) -> None:
        self.names = {HOME: "Zuhause", WG: "WG"}
        self.items = {u: {"purchase": [], "recently": []} for u in self.names}
        self.users = {"anna@example.org": [HOME], "ben@example.org": []}  # mail -> lists
        self.invitation = {
            "uuid": INVITE, "bringListUuid": WG, "listName": "WG",
            "userName": "Clara", "toEmail": "anna@example.org", "state": "PENDING",
        }  # fmt: skip
        self.changes_by: list[str] = []
        self.notifications: list[dict] = []
        self.app = web.Application()
        self.app.add_routes([
            web.post("/v2/bringauth", self.login),
            web.post("/v2/bringauth/token", self.token),
            web.get("/v2/bringusers/{user}", self.account),
            web.get("/bringusersettings/{user}", self.settings),
            web.get("/bringusers/{user}/lists", self.lists),
            web.get("/v2/bringlists/{list}", self.get_list),
            web.put("/v2/bringlists/{list}/items", self.change),
            web.post("/v2/bringnotifications/lists/{list}", self.notify),
            web.get("/v2/bringusers/{user}/invitations", self.invitations),
            web.get("/v2/bringinvitations/{uuid}", self.get_invitation),
            web.put("/v2/bringinvitations/{uuid}", self.accept),
            web.route("*", "/v2/bringusers/{user}/mqttclients/{id}", self.push),
        ])  # fmt: skip

    def user(self, req: web.Request) -> str:
        mail = req.headers.get("Authorization", "").removeprefix("Bearer access-")
        if mail not in self.users:
            raise web.HTTPUnauthorized(text="{}")
        return mail

    def tokens(self, mail: str) -> dict:
        return {
            "access_token": f"access-{mail}", "refresh_token": f"refresh-{mail}",
            "token_type": "Bearer", "expires_in": 604799,
        }  # fmt: skip

    def put(self, list_uuid: str, name: str, spec: str = "", where: str = "purchase", id: str = "") -> None:
        lst = self.items[list_uuid]
        id = id or str(uuid.uuid4())
        for key in lst:
            lst[key] = [i for i in lst[key] if i["uuid"] != id]
        if where in lst:
            lst[where].append({"uuid": id, "itemId": name, "specification": spec, "attributes": []})

    async def login(self, req: web.Request) -> web.Response:
        data = await req.post()
        if data["email"] not in self.users or data["password"] != PASSWORD:
            return web.json_response({"message": "no", "error": "x", "error_description": "x", "errorcode": 0}, status=401)
        mail = data["email"]
        return web.json_response({
            "uuid": mail, "publicUuid": f"pub-{mail}", "bringListUUID": HOME, "email": mail, **self.tokens(mail)
        })  # fmt: skip

    async def token(self, req: web.Request) -> web.Response:
        return web.json_response(self.tokens((await req.post())["refresh_token"].removeprefix("refresh-")))

    async def account(self, req: web.Request) -> web.Response:
        mail = self.user(req)
        return web.json_response({
            "email": mail, "emailVerified": True, "premiumConfiguration": {}, "publicUserUuid": f"pub-{mail}",
            "userLocale": {"language": "de", "country": "DE"}, "userUuid": mail,
        })  # fmt: skip

    async def settings(self, req: web.Request) -> web.Response:
        lists = self.users[self.user(req)]
        setting = [{"key": "listArticleLanguage", "value": "de-DE"}]
        return web.json_response(
            {"usersettings": [], "userlistsettings": [{"listUuid": u, "usersettings": setting} for u in lists]}
        )

    async def lists(self, req: web.Request) -> web.Response:
        lists = self.users[self.user(req)]
        return web.json_response({"lists": [{"listUuid": u, "name": self.names[u], "theme": "x"} for u in lists]})

    async def get_list(self, req: web.Request) -> web.Response:
        uid = req.match_info["list"]
        if uid not in self.users[self.user(req)]:
            raise web.HTTPForbidden
        return web.json_response({"uuid": uid, "status": "SHARED", "items": self.items[uid]})

    async def change(self, req: web.Request) -> web.Response:
        mail, uid = self.user(req), req.match_info["list"]
        if uid not in self.users[mail]:
            raise web.HTTPForbidden
        self.changes_by.append(mail)
        where = {"TO_PURCHASE": "purchase", "TO_RECENTLY": "recently", "REMOVE": ""}
        for c in (await req.json())["changes"]:
            self.put(uid, c["itemId"], c["spec"], where[c["operation"]], c["uuid"])
        return web.Response(status=204)

    async def notify(self, req: web.Request) -> web.Response:
        self.notifications.append(await req.json())
        return web.Response(status=204)

    async def invitations(self, req: web.Request) -> web.Response:
        mine = self.invitation["toEmail"] == self.user(req) and self.invitation["state"] == "PENDING"
        return web.json_response({"invitations": [self.invitation] if mine else []})

    async def get_invitation(self, req: web.Request) -> web.Response:
        if req.match_info["uuid"] != INVITE:
            raise web.HTTPNotFound
        return web.json_response(self.invitation)

    async def accept(self, req: web.Request) -> web.Response:
        mail, data = self.user(req), await req.post()
        if req.match_info["uuid"] != INVITE or dict(data) != {"state": "ACCEPTED", "email": mail}:
            raise web.HTTPBadRequest
        self.users[mail].append(self.invitation["bringListUuid"])
        self.invitation["state"] = "ACCEPTED"
        return web.json_response({"bringListUUID": WG})

    async def push(self, req: web.Request) -> web.Response:
        return web.json_response({"enabled": False})
