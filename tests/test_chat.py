"""Live chat on the phone: Twitch read anonymously, YouTube's own chat page."""

import asyncio

from aiohttp import web

from project_control.core.actions import FakeLaptop
from project_control.core.chat import (
    ChatFeed,
    TwitchChat,
    parse_line,
    twitch_channel,
    youtube_chat_url,
)
from project_control.core.hub import Hub
from project_control.core.settings import Settings, parse

LINE = (
    "@badge-info=;color=#1E90FF;display-name=Ravi\\sK;emotes= :ravik!ravik@ravik.tmi.twitch.tv "
    "PRIVMSG #sanket :hello <b>there</b>"
)


def test_a_chat_line_becomes_plain_words():
    message = parse_line(LINE)
    assert message.name == "Ravi K" and message.color == "#1E90FF"
    assert message.text == "hello <b>there</b>"  # shown as text on the phone, never HTML
    action = parse_line(":a!a@a PRIVMSG #c :\x01ACTION waves\x01")
    assert action.text == "waves" and action.name == "a"
    assert parse_line(":tmi.twitch.tv 001 justinfan1 :Welcome") is None
    assert parse_line("PING :tmi.twitch.tv") is None


def test_channel_names_and_youtube_links():
    assert twitch_channel("SanketPlays") == "sanketplays"
    assert twitch_channel("https://www.twitch.tv/SanketPlays/videos") == "sanketplays"
    assert twitch_channel("#x") == "" and twitch_channel("no spaces please") == ""
    chat = "https://www.youtube.com/live_chat?is_popout=1&v="
    assert youtube_chat_url("https://www.youtube.com/watch?v=abcDEF12345") == chat + "abcDEF12345"
    assert youtube_chat_url("https://youtu.be/abcDEF12345") == chat + "abcDEF12345"
    assert youtube_chat_url("youtube.com/live/abcDEF12345") == chat + "abcDEF12345"
    assert youtube_chat_url("@SanketPlays") == "https://www.youtube.com/@SanketPlays/live"
    assert youtube_chat_url("https://m.youtube.com/@SanketPlays") == (
        "https://www.youtube.com/@SanketPlays/live"
    )
    assert youtube_chat_url("https://evil.example/watch?v=abcDEF12345") == ""


async def test_twitch_chat_is_read_anonymously_and_reconnects():
    heard = []
    joined = asyncio.Event()

    async def chat_server(request):
        socket = web.WebSocketResponse()
        await socket.prepare(request)
        async for frame in socket:
            heard.append(frame.data)
            if frame.data.startswith("JOIN"):
                joined.set()
                await socket.send_str(":justinfan1!x@x JOIN #sanket\r\n" + LINE + "\r\n")
                await socket.send_str("PING :tmi.twitch.tv")
        return socket

    app = web.Application()
    app.router.add_get("/", chat_server)
    runner = web.AppRunner(app)
    await runner.setup()
    site = web.TCPSite(runner, "127.0.0.1", 0)
    await site.start()
    port = site._server.sockets[0].getsockname()[1]
    got = []
    chat = TwitchChat("sanket", got.append, url=f"http://127.0.0.1:{port}/")
    chat.start()
    try:
        await asyncio.wait_for(joined.wait(), 3)
        for _ in range(100):
            if got and any(line.startswith("PONG") for line in heard):
                break
            await asyncio.sleep(0.02)
    finally:
        await chat.stop()
        await runner.cleanup()
    assert got[0].text == "hello <b>there</b>" and chat.status == "live"
    assert any(line.startswith("NICK justinfan") for line in heard)  # anonymous: no account
    assert "JOIN #sanket" in heard and any(line.startswith("PONG") for line in heard)
    assert not any(line.startswith("PRIVMSG") for line in heard)  # it never writes in chat


async def test_the_feed_keeps_recent_messages_for_a_phone_that_comes_later():
    sent = []
    feed = ChatFeed(sent.append)
    await feed.use("", "@SanketPlays")
    assert sent[-1]["youtube"] == "https://www.youtube.com/@SanketPlays/live"
    feed._message(parse_line(LINE))
    assert sent[-1] == {"type": "chat", "new": [feed.recent[0].to_dict()]}
    assert feed.info()["messages"][0]["name"] == "Ravi K"


async def test_chat_is_set_from_the_laptop_and_kept_in_the_settings():
    hub = Hub(Settings(), FakeLaptop())
    assert not (await hub.set_chat("not a channel!", "")).ok
    assert not (await hub.set_chat("", "https://evil.example/x")).ok
    outcome = await hub.set_chat("https://twitch.tv/SanketPlays", "@SanketPlays")
    try:
        assert outcome.ok and hub.settings.chat_twitch == "sanketplays"
        data = hub.settings.to_dict()
        assert data["chat"] == {"twitch": "sanketplays", "youtube": "@SanketPlays"}
        assert parse(data).chat_youtube == "@SanketPlays"
        sent = []
        hub.add_phone(sent.append)
        assert sent[-1]["type"] == "chat" and sent[-1]["twitch"] == "sanketplays"
        assert (await hub.set_chat("", "")).text == "Live chat is off"
        assert "chat" not in hub.settings.to_dict()
    finally:
        await hub.chat.stop()
