from pathlib import Path
from unittest.mock import AsyncMock, Mock

import pytest
import pytest_asyncio
from aiohttp import web
from fake_bring import HOME, INVITE, PASSWORD, WG, FakeBring
from maubot.testing import *  # noqa: F403

from bring_bridge import BringBridge, Config
from bring_bridge.db import upgrade_table
from bring_bridge.items import parse

ANNA, BEN, ROOM = "@anna:example.com", "@ben:example.com", "!room:example.com"


@pytest.fixture
def maubot_plugin_path():
    return Path(__file__).parent.parent


@pytest.fixture
def maubot_upgrade_table():
    return upgrade_table


@pytest.fixture
def maubot_plugin_class():
    return BringBridge


@pytest.fixture
def maubot_plugin_config_class():
    return Config


@pytest_asyncio.fixture
async def fake():
    fake = FakeBring()
    runner = web.AppRunner(fake.app)
    await runner.setup()
    site = web.TCPSite(runner, "127.0.0.1", 0)
    await site.start()
    fake.url = f"http://127.0.0.1:{site._server.sockets[0].getsockname()[1]}/"
    yield fake
    await runner.cleanup()


@pytest.fixture
def maubot_plugin_config_overrides(fake):
    return {"bring_url": fake.url, "poll_interval": 3600}


@pytest_asyncio.fixture
async def say(maubot_test_bot, maubot_plugin):
    bot = maubot_test_bot
    bot.client.get_joined_members = AsyncMock(return_value={ANNA: None, "@bot": None})
    bot.client.redact = AsyncMock()
    levels = Mock(get_user_level=Mock(return_value=0))
    bot.client.get_state_event = AsyncMock(return_value=levels)

    async def say(text, sender=ANNA):
        bot.responded.clear()
        await bot.send(text, room_id=ROOM, sender=sender)
        return bot.responded[-1].content.body

    yield say
    await maubot_plugin.stop()


@pytest.mark.parametrize(
    ("text", "items"),
    [
        ("Milch (2 l), Brot", [("Milch", "2 l"), ("Brot", "")]),
        ("Milch (1,5 l, fettarm)\nEier", [("Milch", "1,5 l, fettarm"), ("Eier", "")]),
        ("1,5 l Milch", [("1,5 l Milch", "")]),
        (" , \n(leer)", []),
    ],
)
def test_parse(text, items):
    assert parse(text) == items


@pytest.mark.asyncio
async def test_join_by_invitation_and_edit(say, fake):
    assert "falsch" in await say("!bring login anna@example.org nope")
    assert "Eingeloggt" in await say(f"!bring login anna@example.org {PASSWORD}")
    assert INVITE in await say("!bring lists")
    assert "verknüpft" in await say(f"!bring join https://web.getbring.com/invitations/{INVITE}")
    assert WG in fake.users["anna@example.org"]

    assert await say("!bring add milch (2 l), Brot") == "➕ Milch (2 l), Brot"
    assert await say("!bring add Milch") == "➕ Milch (2 l)"  # no duplicate, keeps the amount
    assert await say("!bring done MILCH", BEN) == "✅ Milch (2 l)"  # via Anna's account
    assert await say("!bring") == "🛒 WG (1)\n• Brot"
    assert "nicht auf der Liste" in await say("!bring done Milch")


@pytest.mark.asyncio
async def test_permissions_and_announcements(say, fake, maubot_test_bot, maubot_plugin):
    await say(f"!bring login anna@example.org {PASSWORD}")
    await say("!bring join zuhause")
    assert "dürfen nur" in await say("!bring leave", BEN)

    fake.put(HOME, "Käse")
    maubot_test_bot.responded.clear()
    await maubot_plugin._refresh_all()
    assert maubot_test_bot.responded[-1].content.body == "🛒 Zuhause\n➕ Käse"

    maubot_plugin.clients.clear()  # as after a restart: resume with the refresh token
    assert "Käse" in await say("!bring")
    await say("!bring logout")
    assert "keiner Liste" in await say("!bring")


@pytest.mark.asyncio
async def test_openid_only_asks_known_servers(maubot_plugin):
    with pytest.raises(Exception, match="nicht freigeschaltet"):
        await maubot_plugin._verify_openid("token", "evil.example")
    await maubot_plugin.stop()
