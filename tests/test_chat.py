"""Live chat on the phone: Twitch and YouTube, read with no account."""

import asyncio
import json

from aiohttp import web

from project_control.core.actions import FakeLaptop
from project_control.core.chat import (
    ChatFeed,
    TwitchChat,
    YouTubeChat,
    parse_line,
    parse_youtube_action,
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
    feed.flush_seconds = 0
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


def _yt(item_id, name, runs, paid=""):
    renderer = {"id": item_id, "authorName": {"simpleText": name}, "message": {"runs": runs}}
    if paid:
        renderer["purchaseAmountText"] = {"simpleText": paid}
        kind = "liveChatPaidMessageRenderer"
    else:
        kind = "liveChatTextMessageRenderer"
    return {"addChatItemAction": {"item": {kind: renderer}}}


def test_a_youtube_message_becomes_plain_words():
    runs = [
        {"text": "gg <b>wp</b> "},
        {"emoji": {"emojiId": "\U0001f525", "shortcuts": [":fire:"]}},
        {"emoji": {"emojiId": "UCx/abc", "shortcuts": [":yt:"], "isCustomEmoji": True}},
    ]
    item_id, message = parse_youtube_action(_yt("a1", "@Ravi", runs))
    assert item_id == "a1" and message.name == "Ravi" and message.platform == "youtube"
    assert message.text == "gg <b>wp</b> \U0001f525:yt:"  # plain text on the phone
    assert message.to_dict()["platform"] == "youtube"
    _, paid = parse_youtube_action(_yt("a2", "Sam", [{"text": "love it"}], paid="\u20b9100"))
    assert paid.text == "\u20b9100 love it"
    assert parse_youtube_action({"markChatItemAsDeletedAction": {}}) is None
    assert parse_youtube_action(_yt("a3", "Sam", [])) is None


def _chat_page(actions, continuation="C1"):
    data = {
        "contents": {
            "liveChatRenderer": {
                "actions": actions,
                "continuations": [{"invalidationContinuationData": {"continuation": continuation}}],
                "header": {
                    "liveChatHeaderRenderer": {
                        "viewSelector": {
                            "sortFilterSubMenuRenderer": {
                                "subMenuItems": [
                                    {
                                        "continuation": {
                                            "reloadContinuationData": {"continuation": "TOP"}
                                        }
                                    },
                                    {
                                        "continuation": {
                                            "reloadContinuationData": {"continuation": "ALL"}
                                        }
                                    },
                                ]
                            }
                        }
                    }
                },
            }
        }
    }
    return (
        '<script>ytcfg.set({"INNERTUBE_API_KEY":"k1","INNERTUBE_CLIENT_VERSION":"2.1"});'
        f'window["ytInitialData"] = {json.dumps(data)};</script>'
    )


async def test_youtube_chat_is_read_from_the_public_page_until_it_ends():
    asked = []

    async def page(request):
        assert request.query["v"] == "abcDEF12345"
        return web.Response(text=_chat_page([_yt("m1", "First", [{"text": "hi"}])]))

    async def more(request):
        body = await request.json()
        asked.append((request.query.get("key"), body["continuation"], body["context"]))
        if body["continuation"] == "ALL":  # every message, not "Top chat"
            live = {
                "actions": [
                    _yt("m1", "First", [{"text": "hi"}]),  # seen already: not twice
                    _yt("m2", "Second", [{"text": "yo"}]),
                ],
                "continuations": [
                    {"timedContinuationData": {"continuation": "C2", "timeoutMs": 1}}
                ],
            }
        else:
            live = {"actions": [_yt("m3", "Third", [{"text": "bye"}])]}  # no next: ended
        return web.json_response({"continuationContents": {"liveChatContinuation": live}})

    app = web.Application()
    app.router.add_get("/live_chat", page)
    app.router.add_post("/youtubei/v1/live_chat/get_live_chat", more)
    runner = web.AppRunner(app)
    await runner.setup()
    site = web.TCPSite(runner, "127.0.0.1", 0)
    await site.start()
    port = site._server.sockets[0].getsockname()[1]
    got, statuses = [], []
    chat = YouTubeChat("abcDEF12345", got.append, statuses.append, base=f"http://127.0.0.1:{port}")
    chat.start()
    try:
        for _ in range(300):
            if chat.status == "ended":
                break
            await asyncio.sleep(0.01)
    finally:
        await chat.stop()
        await runner.cleanup()
    assert [m.name for m in got] == ["First", "Second", "Third"]
    assert statuses == ["live", "ended"]
    assert asked[0][0] == "k1" and asked[0][1] == "ALL"
    assert asked[0][2]["client"]["clientVersion"] == "2.1"


async def test_the_feed_follows_the_channels_stream_when_it_goes_live(monkeypatch):
    started = []
    monkeypatch.setattr(YouTubeChat, "start", lambda self: started.append(self.video))
    sent = []
    feed = ChatFeed(sent.append)

    async def not_live(url):
        return "<html>offline</html>"

    feed.fetch = not_live
    await feed.use("", "@SanketPlays")
    await asyncio.sleep(0.01)
    assert feed.info()["youtubeStatus"] == "waiting" and not started

    await feed.use("", "https://youtu.be/abcDEF12345")  # a stream link: read at once
    assert started == ["abcDEF12345"] and feed.info()["youtubeStatus"] == "connecting"
    await feed.use("", "")
    assert feed.youtube is None and feed.info()["youtubeStatus"] == "off"
    await feed.stop()


async def test_a_raid_reaches_the_phones_in_a_few_small_bundles():
    from project_control.core.chat import BUNDLE, ChatMessage

    sent = []
    feed = ChatFeed(sent.append)
    feed.flush_seconds = 0.05
    for n in range(1000):  # a thousand messages at once
        feed._message(ChatMessage(f"viewer{n}", "hype", "", 0, "youtube"))
    assert sent == []  # nothing yet: one bundle soon
    await asyncio.sleep(0.15)
    assert len(sent) == 1 and len(sent[0]["new"]) == BUNDLE
    assert sent[0]["new"][-1]["name"] == "viewer999"  # the newest
    assert len(feed.info()["messages"]) == 100  # a phone opening chat later gets the last 100
    feed._message(ChatMessage("calm", "hi"))
    await asyncio.sleep(0.15)
    assert [m["name"] for m in sent[1]["new"]] == ["calm"]
    await feed.stop()


def test_kick_names_and_messages():
    from project_control.core.chat import kick_channel, parse_kick

    assert kick_channel("SanketPlays") == "sanketplays"
    assert kick_channel("https://kick.com/SanketPlays?x=1") == "sanketplays"
    assert kick_channel("no spaces") == "" and kick_channel("ab") == ""
    raw = json.dumps(
        {
            "content": "gg [emote:37226:KEKW] <b>wp</b>",
            "sender": {"username": "Ravi", "identity": {"color": "#53FC18"}},
        }
    )
    message = parse_kick(raw)
    assert message.name == "Ravi" and message.platform == "kick" and message.color == "#53FC18"
    assert message.text == "gg :KEKW: <b>wp</b>"  # plain text on the phone
    assert message.to_dict()["platform"] == "kick"
    assert parse_kick("not json") is None and parse_kick(json.dumps({"content": "x"})) is None


async def test_kick_chat_finds_the_room_and_listens():
    from project_control.core.chat import KICK_MESSAGE, KickChat

    heard = []

    async def channel(request):
        assert request.match_info["name"] == "sanketplays"
        return web.json_response({"chatroom": {"id": 4242}})

    async def feed(request):
        socket = web.WebSocketResponse()
        await socket.prepare(request)
        await socket.send_str(json.dumps({"event": "pusher:connection_established", "data": "{}"}))
        async for frame in socket:
            heard.append(json.loads(frame.data))
            if heard[-1]["event"] == "pusher:subscribe":
                await socket.send_str(
                    json.dumps({"event": "pusher_internal:subscription_succeeded", "data": "{}"})
                )
                data = json.dumps({"content": "hello", "sender": {"username": "Meera"}})
                await socket.send_str(json.dumps({"event": KICK_MESSAGE, "data": data}))
                await socket.send_str(json.dumps({"event": "pusher:ping", "data": {}}))
        return socket

    app = web.Application()
    app.router.add_get("/channels/{name}", channel)
    app.router.add_get("/feed", feed)
    runner = web.AppRunner(app)
    await runner.setup()
    site = web.TCPSite(runner, "127.0.0.1", 0)
    await site.start()
    port = site._server.sockets[0].getsockname()[1]
    got = []
    chat = KickChat(
        "sanketplays",
        got.append,
        socket_url=f"http://127.0.0.1:{port}/feed",
        channel_page=f"http://127.0.0.1:{port}/channels/{{}}",
    )
    chat.start()
    try:
        for _ in range(200):
            if got and any(h["event"] == "pusher:pong" for h in heard):
                break
            await asyncio.sleep(0.01)
    finally:
        await chat.stop()
        await runner.cleanup()
    assert [m.name for m in got] == ["Meera"] and chat.status == "live"
    assert heard[0]["data"]["channel"] == "chatrooms.4242.v2"
    assert any(h["event"] == "pusher:pong" for h in heard)


async def test_kick_turned_away_says_so():
    from project_control.core.chat import KickChat

    async def refuse(request):
        return web.Response(status=403, text="blocked")

    app = web.Application()
    app.router.add_get("/channels/{name}", refuse)
    runner = web.AppRunner(app)
    await runner.setup()
    site = web.TCPSite(runner, "127.0.0.1", 0)
    await site.start()
    port = site._server.sockets[0].getsockname()[1]
    statuses = []
    chat = KickChat(
        "sanketplays",
        lambda m: None,
        statuses.append,
        channel_page=f"http://127.0.0.1:{port}/channels/{{}}",
    )
    chat.start()
    try:
        for _ in range(100):
            if statuses:
                break
            await asyncio.sleep(0.01)
    finally:
        await chat.stop()
        await runner.cleanup()
    assert statuses == ["blocked"]


async def test_kick_is_set_from_the_laptop_and_kept(monkeypatch):
    from project_control.core.chat import KickChat

    monkeypatch.setattr(KickChat, "start", lambda self: None)
    hub = Hub(Settings(), FakeLaptop())
    assert not (await hub.set_chat("", "", "not a channel!")).ok
    assert (await hub.set_chat("", "", "kick.com/SanketPlays")).ok
    try:
        data = hub.settings.to_dict()
        assert data["chat"]["kick"] == "sanketplays" and parse(data).chat_kick == "sanketplays"
        assert hub.chat.info()["kick"] == "sanketplays"
    finally:
        await hub.chat.stop()


async def test_a_vertical_stream_is_found_on_the_channels_live_tab():
    from project_control.core.chat import find_live_video

    streams = (
        '{"videoId":"oldVideo123","thumbnailOverlays":[{"style":"DEFAULT"}]}'
        '{"videoId":"vertLive123","thumbnailOverlays":[{"style":"LIVE"}]}'
    )

    async def pages(url):
        return streams if url.endswith("/streams") else "<html>no main stream</html>"

    assert await find_live_video("https://www.youtube.com/@SanketPlays/live", pages) == (
        "vertLive123"
    )

    async def nothing(url):
        return '{"videoId":"oldVideo123","style":"DEFAULT"}'

    assert await find_live_video("https://www.youtube.com/@SanketPlays/live", nothing) == ""


async def test_going_live_makes_the_feed_look_at_once(monkeypatch):
    started = []
    monkeypatch.setattr(YouTubeChat, "start", lambda self: started.append(self.video))
    feed = ChatFeed(lambda message: None)
    live = {"now": False}

    async def page(url):
        if live["now"] and url.endswith("/live"):
            return '"isLiveNow":true "videoId":"abcDEF12345"'
        return "<html>offline</html>"

    feed.fetch = page
    await feed.use("", "@SanketPlays")
    await asyncio.sleep(0.01)
    assert not started
    live["now"] = True
    feed.went_live()  # OBS started streaming: no waiting a minute
    for _ in range(50):
        await asyncio.sleep(0.01)
        if started:
            break
    assert started == ["abcDEF12345"]
    await feed.stop()


def test_both_live_tab_layouts_and_every_live_stream():
    from project_control.core.chat import live_on_streams_tab

    page = (
        '{"contentId":"mainLive123","badgeStyle":"THUMBNAIL_OVERLAY_BADGE_STYLE_LIVE"}'
        '{"contentId":"pastVideo12","badgeStyle":"THUMBNAIL_OVERLAY_BADGE_STYLE_DEFAULT"}'
        '{"videoId":"vertLive123","thumbnailOverlays":[{"style":"LIVE"}]}'
    )
    assert live_on_streams_tab(page) == ["mainLive123", "vertLive123"]
    assert live_on_streams_tab("") == []


async def test_a_main_and_a_vertical_stream_are_read_together(monkeypatch):
    started = []
    monkeypatch.setattr(YouTubeChat, "start", lambda self: started.append(self.video))
    feed = ChatFeed(lambda message: None)

    async def pages(url):
        if url.endswith("/live"):
            return '"isLiveNow":true "videoId":"mainLive123"'
        return '{"contentId":"vertLive123","badgeStyle":"BADGE_STYLE_LIVE"}'

    feed.fetch = pages
    await feed.use("", "@SanketPlays")
    for _ in range(50):
        await asyncio.sleep(0.01)
        if len(started) == 2:
            break
    assert started == ["mainLive123", "vertLive123"]
    await feed.stop()


async def test_chat_turned_off_on_youtube_says_so():
    from aiohttp import web

    async def page(request):
        data = {"contents": {"messageRenderer": {"text": {"runs": [{"text": "Chat is disabled"}]}}}}
        return web.Response(text=f"<script>var ytInitialData = {json.dumps(data)};</script>")

    app = web.Application()
    app.router.add_get("/live_chat", page)
    runner = web.AppRunner(app)
    await runner.setup()
    site = web.TCPSite(runner, "127.0.0.1", 0)
    await site.start()
    port = site._server.sockets[0].getsockname()[1]
    statuses = []
    chat = YouTubeChat("abcDEF12345", lambda m: None, statuses.append, f"http://127.0.0.1:{port}")
    chat.start()
    for _ in range(100):
        await asyncio.sleep(0.01)
        if "disabled" in statuses:
            break
    await chat.stop()
    await runner.cleanup()
    assert statuses == ["disabled"]  # said once, not "reconnecting" forever
