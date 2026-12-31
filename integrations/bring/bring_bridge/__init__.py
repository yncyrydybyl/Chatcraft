from __future__ import annotations

import asyncio
import functools
import secrets
import time
import uuid as uuidlib
from dataclasses import dataclass, field

from aiohttp import ClientError, web
from bring_api import (
    BringAuthException,
    BringException,
    BringItemOperation,
    BringListChangedMessage,
    BringNotificationType,
    BringPushListener,
)
from bring_api.types import Items
from maubot import MessageEvent, Plugin
from maubot.handlers import command, event
from maubot.handlers import web as webapp
from mautrix.errors import MatrixRequestError
from mautrix.types import EventType, Membership, StateEvent
from mautrix.util.async_db import UpgradeTable
from mautrix.util.config import BaseProxyConfig, ConfigUpdateHelper
from ruamel.yaml import YAML

from .client import BringClient
from .db import upgrade_table
from .items import UUID_RE, diff, find, parse, render

WIDGET_EVENT = EventType.find("im.vector.modular.widgets", EventType.Class.STATE)
WIDGET_QUERY = "roomId=$matrix_room_id&widgetId=$matrix_widget_id&theme=$org.matrix.msc2873.client_theme"
LOGIN_TTL, SESSION_TTL, MEMBER_TTL = 600, 24 * 3600, 60
NOTIFICATIONS = {
    "los": BringNotificationType.GOING_SHOPPING,
    "fertig": BringNotificationType.SHOPPING_DONE,
    "dringend": BringNotificationType.URGENT_MESSAGE,
}
HELP = """🛒 Bring!-Bridge
!bring – Liste anzeigen
!bring add Milch (2 l), Brot – hinzufügen
!bring done Milch – abhaken
!bring rm Milch – löschen
!bring notify los|fertig|dringend [Artikel] – Mitglieder der Liste benachrichtigen
!bring widget – Widget in den Raum legen
!bring login – eigenes Bring!-Konto verbinden (nur im Direktchat)
!bring lists – eigene Listen und offene Einladungen
!bring join <Name|Nummer|Einladungslink> – Liste beitreten und mit dem Raum verknüpfen
!bring leave – Verknüpfung mit dem Raum lösen
!bring logout – Bring!-Konto trennen"""


class Config(BaseProxyConfig):
    def do_update(self, helper: ConfigUpdateHelper) -> None:
        for key in ("poll_interval", "announce", "openid_servers", "bring_url"):
            helper.copy(key)


class UserError(Exception):
    """An error whose text is shown to the user."""

    def __init__(self, text: str, status: int = 400) -> None:
        super().__init__(text)
        self.status = status


@dataclass
class Link:
    """A Matrix room connected to a Bring! list."""

    room_id: str
    list_uuid: str
    list_name: str
    owner: str
    items: Items | None = None
    lock: asyncio.Lock = field(default_factory=asyncio.Lock)


def explain(e: Exception) -> UserError:
    if isinstance(e, UserError):
        return e
    if isinstance(e, BringAuthException):
        return UserError("Bring! hat die Anmeldung abgelehnt. Bitte neu einloggen: !bring login")
    return UserError("Bring! ist gerade nicht erreichbar oder hat die Anfrage abgelehnt.", 502)


def replies(func):
    """Command handler: send the returned text (or the error) as a plain notice."""

    @functools.wraps(func)
    async def wrapper(self: BringBridge, evt: MessageEvent, **kwargs) -> None:
        try:
            text = await func(self, evt, **kwargs)
        except (UserError, BringException) as e:
            self.log.debug("Command failed", exc_info=True)
            text = f"⚠️ {explain(e)}"
        await self.client.send_notice(evt.room_id, text=text)

    return wrapper


def api(func):
    """Web handler: authenticate the session, return JSON."""

    @functools.wraps(func)
    async def wrapper(self: BringBridge, req: web.Request) -> web.Response:
        try:
            token = req.headers.get("Authorization", "").removeprefix("Bearer ")
            mxid, expires = self.sessions.get(token, ("", 0))
            if expires < time.time():
                raise UserError("Sitzung abgelaufen", 401)
            try:
                body = await req.json() if req.can_read_body else {}
            except ValueError:
                body = None
            if not isinstance(body, dict) or not all(isinstance(v, str) for v in body.values()):
                raise UserError("Ungültige Anfrage")
            return web.json_response(await func(self, mxid, {**req.query, **body}))
        except (UserError, BringException) as e:
            self.log.debug("Widget request failed", exc_info=True)
            err = explain(e)
            return web.json_response({"error": str(err)}, status=err.status)

    return wrapper


class BringBridge(Plugin):
    @classmethod
    def get_config_class(cls) -> type[BaseProxyConfig]:
        return Config

    @classmethod
    def get_db_upgrade_table(cls) -> UpgradeTable:
        return upgrade_table

    async def start(self) -> None:
        self.config.load_and_update()
        # Standalone maubot does not merge base-config.yaml, so keep the defaults at hand.
        self.defaults = YAML(typ="safe").load(self.loader.sync_read_file("base-config.yaml"))
        self.clients: dict[str, BringClient] = {}
        self.client_lock = asyncio.Lock()
        self.push: dict[str, asyncio.Task] = {}
        self.login_tokens: dict[str, tuple[str, float]] = {}
        self.sessions: dict[str, tuple[str, float]] = {}
        self.members: dict[tuple[str, str], float] = {}
        self.links = {
            row["room_id"]: Link(**dict(row))
            for row in await self.database.fetch("SELECT room_id, list_uuid, list_name, owner FROM bring_room")
        }
        self.poller = asyncio.create_task(self._poll())

    async def stop(self) -> None:
        tasks = [self.poller, *self.push.values()]
        for task in tasks:
            task.cancel()
        await asyncio.gather(*tasks, return_exceptions=True)

    def setting(self, key: str):
        value = self.config[key]
        return self.defaults[key] if value is None else value

    # --- Bring! accounts -------------------------------------------------------------

    async def bring(self, mxid: str) -> BringClient | None:
        """The user's logged in Bring! client, or None if they have no account linked."""
        async with self.client_lock:
            if mxid in self.clients:
                return self.clients[mxid]
            row = await self.database.fetchrow("SELECT * FROM bring_account WHERE mxid=$1", mxid)
            if not row:
                return None
            client = BringClient(self.http, row["mail"], "", self.setting("bring_url"))
            await client.resume(row["uuid"], row["public_uuid"], row["refresh_token"])
            self.clients[mxid] = client
            return client

    async def need_bring(self, mxid: str) -> BringClient:
        if client := await self.bring(mxid):
            return client
        raise UserError("Du hast noch kein Bring!-Konto verbunden. Schreib mir im Direktchat: !bring login")

    async def login(self, mxid: str, mail: str, password: str) -> str:
        client = BringClient(self.http, mail, password, self.setting("bring_url"))
        try:
            auth = await client.login()
        except BringAuthException as e:
            raise UserError("E-Mail oder Passwort falsch.") from e
        client.password = ""
        await self.database.execute(
            """INSERT INTO bring_account (mxid, mail, uuid, public_uuid, refresh_token, push_id)
               VALUES ($1, $2, $3, $4, $5, $6)
               ON CONFLICT (mxid) DO UPDATE SET mail=excluded.mail, uuid=excluded.uuid,
                   public_uuid=excluded.public_uuid, refresh_token=excluded.refresh_token""",
            mxid, mail, auth.uuid, auth.publicUuid, auth.refresh_token, str(uuidlib.uuid4()),
        )  # fmt: skip
        self.clients[mxid] = client
        self._stop_push(mxid)
        return f"✅ Eingeloggt als {mail}. Weiter mit !bring lists und !bring join."

    async def lists(self, client: BringClient) -> dict[str, str]:
        return {entry.listUuid: entry.name for entry in (await client.load_lists()).lists}

    # --- Rooms -----------------------------------------------------------------------

    def link(self, room_id: str) -> Link:
        if link := self.links.get(room_id):
            return link
        raise UserError("Dieser Raum ist mit keiner Liste verknüpft. Siehe !bring lists und !bring join.")

    async def check_may_relink(self, room_id: str, mxid: str) -> None:
        link = self.links.get(room_id)
        if not link or link.owner == mxid:
            return
        levels = await self.client.get_state_event(room_id, EventType.ROOM_POWER_LEVELS)
        create = await self.client.get_state_event(room_id, EventType.ROOM_CREATE, format="event")
        if levels.get_user_level(mxid, create) < 50:
            raise UserError(f"Das dürfen nur {link.owner} und die Moderation des Raums.")

    async def join(self, room_id: str, mxid: str, target: str) -> str:
        await self.check_may_relink(room_id, mxid)
        client = await self.need_bring(mxid)
        lists = await self.lists(client)
        if match := UUID_RE.search(target):
            list_uuid = match[0].lower()
            if list_uuid not in lists:
                try:
                    invitation = await client.invitation(list_uuid)
                except BringException as e:
                    raise UserError("Diese Einladung gibt es nicht (mehr).") from e
                list_uuid = invitation["bringListUuid"]
                if list_uuid not in lists:  # accepting twice is an error for Bring!
                    await client.accept_invitation(match[0])
                    lists = await self.lists(client)
                    await client.reload_user_list_settings()
                    await client.reload_article_translations()
        elif target.isdecimal() and 0 < int(target) <= len(lists):
            list_uuid = list(lists)[int(target) - 1]
        else:
            list_uuid = next((u for u, n in lists.items() if n.casefold() == target.casefold()), "")
        if list_uuid not in lists:
            raise UserError(f"Keine Liste und keine Einladung „{target}“ gefunden. Siehe !bring lists")

        link = Link(room_id, list_uuid, lists[list_uuid], mxid)
        await self.refresh(link)
        await self.database.execute(
            """INSERT INTO bring_room (room_id, list_uuid, list_name, owner) VALUES ($1, $2, $3, $4)
               ON CONFLICT (room_id) DO UPDATE SET list_uuid=excluded.list_uuid,
                   list_name=excluded.list_name, owner=excluded.owner""",
            room_id, list_uuid, link.list_name, mxid,
        )  # fmt: skip
        self.links[room_id] = link
        await self._ensure_push(mxid)
        return (
            f"🔗 Raum mit „{link.list_name}“ verknüpft. Alle hier können die Liste jetzt sehen und "
            f"ändern – ohne eigenes Bring!-Konto über das von {mxid}.\n\n{render(link.list_name, link.items)}"
        )

    async def unlink(self, *room_ids: str) -> None:
        for room_id in room_ids:
            self.links.pop(room_id, None)
            await self.database.execute("DELETE FROM bring_room WHERE room_id=$1", room_id)
        for mxid in set(self.push) - {link.owner for link in self.links.values()}:
            self._stop_push(mxid)

    async def refresh(self, link: Link, announce: bool = False) -> None:
        old, link.items = link.items, (await (await self.need_bring(link.owner)).get_list(link.list_uuid)).items
        if announce and old and self.setting("announce") and (changes := diff(old, link.items)):
            await self.client.send_notice(link.room_id, text="\n".join([f"🛒 {link.list_name}", *changes]))

    async def change(self, room_id: str, mxid: str, op: BringItemOperation, wanted: list[tuple[str, str]]) -> str:
        """Apply an operation to items given as (name, specification)."""
        link = self.link(room_id)
        if not wanted:
            raise UserError("Welcher Artikel?")
        async with link.lock:
            # Report changes made elsewhere first, so that only our own stay silent below.
            await self.refresh(link, announce=True)
            # Prefer the sender's own account so Bring! attributes the change to them.
            client = await self.bring(mxid)
            if not client or link.list_uuid not in await self.lists(client):
                client = await self.need_bring(link.owner)
            changes, labels = [], []
            for name, spec in wanted:
                current = find(link.items.purchase, name, spec)
                known = current or find(link.items.recently, name, spec)
                if op is BringItemOperation.ADD:
                    name = known.itemId if known else name[0].upper() + name[1:]
                    spec = spec or (current.specification if current else "")
                elif not (known := current if op is BringItemOperation.COMPLETE else known):
                    raise UserError(f"„{name}“ steht nicht auf der Liste.")
                else:
                    name, spec = known.itemId, known.specification
                changes.append(
                    {"itemId": name, "spec": spec, "uuid": known.uuid if known else str(uuidlib.uuid4())}
                )
                labels.append(f"{name} ({spec})" if spec else name)
            await client.batch_update_list(link.list_uuid, changes, op)
            await self.refresh(link)
        return ", ".join(labels)

    # --- Live updates ----------------------------------------------------------------

    async def _refresh_all(self, list_uuid: str | None = None) -> None:
        for link in list(self.links.values()):
            if list_uuid in (None, link.list_uuid):
                try:
                    async with link.lock:
                        await self.refresh(link, announce=True)
                except Exception as e:
                    self.log.warning("Refreshing the list of %s failed: %s", link.room_id, e)

    async def _poll(self) -> None:
        while True:
            for mxid in {link.owner for link in self.links.values()}:
                try:
                    await self._ensure_push(mxid)
                except Exception as e:
                    self.log.warning("Bring! login of %s failed: %s", mxid, e)
            await self._refresh_all()
            await asyncio.sleep(self.setting("poll_interval"))

    async def _ensure_push(self, mxid: str) -> None:
        if mxid in self.push and not self.push[mxid].done():
            return
        if client := await self.bring(mxid):
            push_id = await self.database.fetchval("SELECT push_id FROM bring_account WHERE mxid=$1", mxid)
            listener = BringPushListener(client, push_id, self._on_push)
            self.push[mxid] = asyncio.create_task(listener.run())

    def _stop_push(self, mxid: str) -> None:
        if task := self.push.pop(mxid, None):
            task.cancel()

    def _on_push(self, message) -> None:
        if isinstance(message, BringListChangedMessage):
            task = asyncio.create_task(self._refresh_all(message.listUuid))
            self._refreshing = {t for t in getattr(self, "_refreshing", ()) if not t.done()} | {task}

    @event.on(EventType.ROOM_MEMBER)
    async def on_member(self, evt: StateEvent) -> None:
        """Stop sharing a list when its owner (or the bot) is gone."""
        if evt.content.membership in (Membership.LEAVE, Membership.BAN):
            self.members.pop((evt.room_id, evt.state_key), None)
            link = self.links.get(evt.room_id)
            if link and evt.state_key in (link.owner, self.client.mxid):
                await self.unlink(evt.room_id)

    # --- Commands --------------------------------------------------------------------

    @command.new("bring", aliases=("einkauf",), require_subcommand=False, must_consume_args=False)
    @replies
    async def cmd(self, evt: MessageEvent) -> str:
        if len(evt.content.body.split()) > 1:
            return HELP
        link = self.link(evt.room_id)
        async with link.lock:
            await self.refresh(link)
        return render(link.list_name, link.items)

    @cmd.subcommand("add", aliases=("+", "hinzu"))
    @command.argument("text", pass_raw=True)
    @replies
    async def cmd_add(self, evt: MessageEvent, text: str) -> str:
        return "➕ " + await self.change(evt.room_id, evt.sender, BringItemOperation.ADD, parse(text))

    @cmd.subcommand("done", aliases=("ok", "x", "erledigt"))
    @command.argument("text", pass_raw=True)
    @replies
    async def cmd_done(self, evt: MessageEvent, text: str) -> str:
        return "✅ " + await self.change(evt.room_id, evt.sender, BringItemOperation.COMPLETE, parse(text))

    @cmd.subcommand("rm", aliases=("-", "weg"))
    @command.argument("text", pass_raw=True)
    @replies
    async def cmd_rm(self, evt: MessageEvent, text: str) -> str:
        return "➖ " + await self.change(evt.room_id, evt.sender, BringItemOperation.REMOVE, parse(text))

    @cmd.subcommand("notify", aliases=("sag",))
    @command.argument("what")
    @command.argument("item", pass_raw=True, required=False)
    @replies
    async def cmd_notify(self, evt: MessageEvent, what: str, item: str) -> str:
        link = self.link(evt.room_id)
        if what not in NOTIFICATIONS or (what == "dringend" and not item):
            raise UserError("So geht's: !bring notify los | fertig | dringend <Artikel>")
        # Only as yourself: the push names the sender on other people's phones.
        client = await self.need_bring(evt.sender)
        if link.list_uuid not in await self.lists(client):
            raise UserError("Dein Bring!-Konto ist nicht Mitglied dieser Liste.")
        await client.notify(link.list_uuid, NOTIFICATIONS[what], item or None)
        return "📣 Benachrichtigung verschickt."

    @cmd.subcommand("lists", aliases=("listen",))
    @replies
    async def cmd_lists(self, evt: MessageEvent) -> str:
        client = await self.need_bring(evt.sender)
        lines = ["Deine Listen:"]
        lines += [f"{n}. {name}" for n, name in enumerate((await self.lists(client)).values(), 1)]
        if invitations := await client.pending_invitations():
            lines.append("\nOffene Einladungen:")
            lines += [
                f"• {i.get('listName')} von {i.get('userName') or i.get('fromEmail')}: !bring join {i['uuid']}"
                for i in invitations
            ]
        return "\n".join(lines)

    @cmd.subcommand("join", aliases=("beitreten",))
    @command.argument("target", pass_raw=True)
    @replies
    async def cmd_join(self, evt: MessageEvent, target: str) -> str:
        if not target:
            raise UserError("Welche Liste? Siehe !bring lists")
        return await self.join(evt.room_id, evt.sender, target.strip())

    @cmd.subcommand("leave", aliases=("unlink",))
    @replies
    async def cmd_leave(self, evt: MessageEvent) -> str:
        link = self.link(evt.room_id)
        await self.check_may_relink(evt.room_id, evt.sender)
        await self.unlink(evt.room_id)
        return f"Verknüpfung mit „{link.list_name}“ gelöst. In Bring! bleibt alles, wie es ist."

    @cmd.subcommand("login")
    @command.argument("credentials", pass_raw=True, required=False)
    @replies
    async def cmd_login(self, evt: MessageEvent, credentials: str) -> str:
        if len(await self.client.get_joined_members(evt.room_id)) > 2:
            raise UserError("Bitte nur im Direktchat mit mir einloggen.")
        if credentials:
            hint = ""
            try:
                await self.client.redact(evt.room_id, evt.event_id, reason="Passwort")
            except MatrixRequestError:
                hint = "\n⚠️ Ich darf hier nichts löschen – bitte lösch deine Nachricht mit dem Passwort selbst."
            mail, _, password = credentials.strip().partition(" ")
            try:
                return await self.login(evt.sender, mail, password.strip()) + hint
            except (UserError, BringException) as e:
                raise UserError(f"{explain(e)}{hint}") from e
        now = time.time()
        self.login_tokens = {t: v for t, v in self.login_tokens.items() if v[1] > now}
        token = secrets.token_urlsafe(32)
        self.login_tokens[token] = (evt.sender, now + LOGIN_TTL)
        return f"Hier einloggen (10 Minuten gültig, nicht weitergeben): {self.webapp_url / 'widget'}#login={token}"

    @cmd.subcommand("logout")
    @replies
    async def cmd_logout(self, evt: MessageEvent) -> str:
        await self.unlink(*[room for room, link in self.links.items() if link.owner == evt.sender])
        await self.database.execute("DELETE FROM bring_account WHERE mxid=$1", evt.sender)
        self.clients.pop(evt.sender, None)
        return "Bring!-Konto getrennt und alle damit verknüpften Räume gelöst."

    @cmd.subcommand("widget")
    @replies
    async def cmd_widget(self, evt: MessageEvent) -> str:
        url = f"{self.webapp_url / 'widget'}?{WIDGET_QUERY}"
        content = {
            "id": "bring",
            "type": "m.custom",
            "name": "Einkaufsliste",
            "url": url,
            "creatorUserId": self.client.mxid,
            "data": {"title": "Bring!"},
        }
        try:
            await self.client.send_state_event(evt.room_id, WIDGET_EVENT, content, state_key="bring")
        except MatrixRequestError:
            return f"Mir fehlt das Recht dafür. Mach mich zur Moderation oder füge es selbst hinzu:\n/addwidget {url}"
        return "🧩 Widget hinzugefügt."

    @cmd.subcommand("help", aliases=("hilfe",))
    @replies
    async def cmd_help(self, evt: MessageEvent) -> str:
        return HELP

    # --- Widget ----------------------------------------------------------------------

    def _static(self, name: str, content_type: str) -> web.Response:
        return web.Response(
            body=self.loader.sync_read_file(f"web/{name}"),
            content_type=content_type,
            charset="utf-8",
            headers={
                "Content-Security-Policy": "default-src 'none'; script-src 'self'; connect-src 'self'; "
                "style-src 'unsafe-inline'; base-uri 'none'; form-action 'none'",
                "Referrer-Policy": "no-referrer",
                "Cache-Control": "no-cache",
            },
        )

    @webapp.get("/widget")
    async def web_index(self, _: web.Request) -> web.Response:
        return self._static("index.html", "text/html")

    @webapp.get("/app.js")
    async def web_app(self, _: web.Request) -> web.Response:
        return self._static("app.js", "text/javascript")

    @webapp.get("/matrix-widget-api.min.js")
    async def web_widget_api(self, _: web.Request) -> web.Response:
        return self._static("matrix-widget-api.min.js", "text/javascript")

    @webapp.post("/api/session")
    async def web_session(self, req: web.Request) -> web.Response:
        """Trade a one-time login link or a Matrix OpenID token for a session."""
        now = time.time()
        try:
            body = await req.json()
            if "login" in body:
                mxid, expires = self.login_tokens.pop(body["login"], ("", 0))
                if expires < now:
                    raise UserError("Der Link ist abgelaufen. Neu anfordern mit !bring login", 401)
            else:
                mxid = await self._verify_openid(body["access_token"], body["matrix_server_name"])
        except UserError as e:
            return web.json_response({"error": str(e)}, status=e.status)
        except (KeyError, TypeError, ValueError, AttributeError):
            return web.json_response({"error": "Ungültige Anfrage"}, status=400)
        self.sessions = {t: v for t, v in self.sessions.items() if v[1] > now}
        token = secrets.token_urlsafe(32)
        self.sessions[token] = (mxid, now + SESSION_TTL)
        return web.json_response({"token": token, "mxid": mxid})

    async def _verify_openid(self, access_token: str, server: str) -> str:
        # Only ask servers from the config: the name comes from the browser.
        servers = {self.client.parse_user_id(self.client.mxid)[1]: str(self.client.api.base_url)}
        servers.update(self.setting("openid_servers"))
        if server not in servers:
            raise UserError(f"Der Homeserver {server} ist hier nicht freigeschaltet.", 403)
        url = servers[server].rstrip("/") + "/_matrix/federation/v1/openid/userinfo"
        try:
            async with self.http.get(url, params={"access_token": access_token}, allow_redirects=False) as resp:
                sub = (await resp.json(content_type=None)).get("sub", "") if resp.status == 200 else ""
        except (ClientError, TimeoutError, ValueError) as e:
            raise UserError("Der Homeserver konnte die Anmeldung nicht prüfen.", 502) from e
        if not sub.startswith("@") or sub.partition(":")[2] != server:
            raise UserError("Matrix-Anmeldung ungültig.", 401)
        return sub

    async def _room(self, mxid: str, data: dict) -> str:
        """The requested room, if the user is in it."""
        room_id = data.get("room", "")
        if self.members.get((room_id, mxid), 0) < time.time():
            try:
                member = await self.client.get_state_event(room_id, EventType.ROOM_MEMBER, mxid)
                joined = member.membership == Membership.JOIN
            except MatrixRequestError:
                joined = False
            if not joined:
                raise UserError("Du oder der Bot seid nicht in diesem Raum.", 403)
            self.members[room_id, mxid] = time.time() + MEMBER_TTL
        return room_id

    @webapp.post("/api/login")
    @api
    async def web_login(self, mxid: str, data: dict) -> dict:
        return {"message": await self.login(mxid, data.get("mail", "").strip(), data.get("password", ""))}

    @webapp.get("/api/state")
    @api
    async def web_state(self, mxid: str, data: dict) -> dict:
        return await self._state(mxid, await self._room(mxid, data))

    async def _state(self, mxid: str, room_id: str) -> dict:
        link = self.links.get(room_id)
        if link and not link.items:
            async with link.lock:
                await self.refresh(link)
        if link:
            return {
                "name": link.list_name,
                "purchase": [{"name": i.itemId, "spec": i.specification} for i in link.items.purchase],
                "recently": [{"name": i.itemId, "spec": i.specification} for i in link.items.recently],
            }
        client = await self.bring(mxid)
        return {"account": bool(client), "lists": list((await self.lists(client)).values()) if client else []}

    @webapp.post("/api/join")
    @api
    async def web_join(self, mxid: str, data: dict) -> dict:
        room_id = await self._room(mxid, data)
        message = await self.join(room_id, mxid, data.get("target", "").strip())
        await self.client.send_notice(room_id, text=message)
        return await self._state(mxid, room_id)

    @webapp.post("/api/item")
    @api
    async def web_item(self, mxid: str, data: dict) -> dict:
        room_id = await self._room(mxid, data)
        ops = {"add": BringItemOperation.ADD, "done": BringItemOperation.COMPLETE, "rm": BringItemOperation.REMOVE}
        if data.get("op") not in ops:
            raise UserError("Ungültige Anfrage")
        items = parse(data.get("text", "")) if "text" in data else [(data.get("name", ""), data.get("spec", ""))]
        await self.change(room_id, mxid, ops[data["op"]], [i for i in items if i[0]])
        return await self._state(mxid, room_id)
