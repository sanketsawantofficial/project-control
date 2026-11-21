"""Live chat on the phone, with no account and no key.

Twitch: its public chat server lets anyone read a channel's chat anonymously (a "justinfan"
name, read-only). The laptop reads it and passes each message to the phones as plain text.
Nothing is sent to Twitch but the channel's name, and the app can never write in chat.

YouTube: its official chat API needs an account and a key, so the laptop reads the stream's
public chat page instead, the way a browser shows it to anyone (YouTubeChat): no account,
no key, read-only. It is unofficial and can break when YouTube changes its page; "Open in
YouTube" on the phone stays as the way round. YouTube's chat can't be shown inside the
deck: YouTube refuses to be framed by a page on a home-network address.

Chat goes from Twitch and YouTube to this laptop and the person's phones, and nowhere else.
"""

from __future__ import annotations

import asyncio
import json
import logging
import random
import re
import time
from collections import deque
from collections.abc import Callable
from dataclasses import dataclass
from typing import Any
from urllib.parse import parse_qs, urlsplit

import aiohttp

log = logging.getLogger(__name__)

TWITCH_CHAT = "wss://irc-ws.chat.twitch.tv:443"
KEEP = 100  # messages kept for a phone that opens chat later
FLUSH_SECONDS = 0.5  # new messages go to the phones in bundles, at most twice a second
BUNDLE = 50  # at most this many in a bundle: in a raid, the newest; the rest are skipped
MAX_TEXT = 500
RETRY_SECONDS = (2, 5, 10, 30)


@dataclass(frozen=True)
class ChatMessage:
    name: str
    text: str
    color: str = ""  # the viewer's own colour, "#RRGGBB", or ""
    at: float = 0.0
    platform: str = "twitch"

    def to_dict(self) -> dict[str, Any]:
        data: dict[str, Any] = {"name": self.name, "text": self.text, "at": int(self.at)}
        if self.color:
            data["color"] = self.color
        if self.platform != "twitch":
            data["platform"] = self.platform
        return data


CHANNEL = re.compile(r"[a-z0-9_]{3,25}")


def twitch_channel(text: str) -> str:
    """A Twitch channel's name from what the person typed: "Name", "#name", or a link
    like twitch.tv/name. "" if it can't be one."""
    words = str(text).strip()
    if "twitch.tv/" in words:
        words = words.split("twitch.tv/", 1)[1].split("/")[0].split("?")[0]
    name = words.lstrip("#@").lower()
    return name if CHANNEL.fullmatch(name) else ""


def youtube_chat_url(text: str) -> str:
    """The page with YouTube's own live chat, from a stream link or a channel name.

    A stream link (watch?v=, youtu.be/, /live/ID) gives the chat page itself; a channel
    ("@name" or a channel link) gives the channel's live page, where the chat is.
    """
    words = str(text).strip()
    if not words:
        return ""
    if "://" not in words and not words.startswith("@") and "/" in words:
        words = "https://" + words
    if "://" in words:
        parts = urlsplit(words)
        host = parts.netloc.lower().removeprefix("www.").removeprefix("m.")
        video = ""
        if host == "youtu.be":
            video = parts.path.strip("/").split("/")[0]
        elif host == "youtube.com":
            video = parse_qs(parts.query).get("v", [""])[0]
            path = parts.path.strip("/").split("/")
            if not video and len(path) == 2 and path[0] == "live":
                video = path[1]
            if not video and path and path[0].startswith("@"):
                words = path[0]
        if video and re.fullmatch(r"[A-Za-z0-9_-]{6,20}", video):
            return f"https://www.youtube.com/live_chat?is_popout=1&v={video}"
        if not words.startswith("@"):
            return ""
    handle = words if words.startswith("@") else "@" + words
    if not re.fullmatch(r"@[A-Za-z0-9._-]{3,30}", handle):
        return ""
    return f"https://www.youtube.com/{handle}/live"


def parse_line(line: str) -> ChatMessage | None:
    """One line from Twitch's chat server, or None if it isn't a chat message."""
    tags: dict[str, str] = {}
    rest = line
    if rest.startswith("@"):
        raw_tags, _, rest = rest[1:].partition(" ")
        for pair in raw_tags.split(";"):
            key, _, value = pair.partition("=")
            tags[key] = value.replace("\\s", " ").replace("\\:", ";").replace("\\\\", "\\")
    if not rest.startswith(":"):
        return None
    prefix, _, rest = rest[1:].partition(" ")
    command, _, rest = rest.partition(" ")
    if command != "PRIVMSG":
        return None
    _, _, text = rest.partition(" :")
    if text.startswith("\x01ACTION ") and text.endswith("\x01"):
        text = text[8:-1]  # "/me waves"
    name = tags.get("display-name") or prefix.split("!")[0]
    color = tags.get("color", "")
    if not re.fullmatch(r"#[0-9A-Fa-f]{6}", color):
        color = ""
    text = " ".join(text.split())[:MAX_TEXT]
    if not name or not text:
        return None
    return ChatMessage(name[:40], text, color, time.time())


class TwitchChat:
    """Reads one channel's chat, anonymously, and keeps reconnecting while it is wanted."""

    def __init__(
        self,
        channel: str,
        on_message: Callable[[ChatMessage], None],
        on_status: Callable[[str], None] = lambda status: None,
        url: str = TWITCH_CHAT,
    ):
        self.channel = channel
        self.on_message = on_message
        self.on_status = on_status
        self.url = url
        self.status = "connecting"
        self._task: asyncio.Task[None] | None = None

    def start(self) -> None:
        if self._task is None:
            self._task = asyncio.create_task(self._run())

    async def stop(self) -> None:
        if self._task is not None:
            self._task.cancel()
            try:
                await self._task
            except asyncio.CancelledError:
                pass
            self._task = None

    def _set(self, status: str) -> None:
        if status != self.status:
            self.status = status
            self.on_status(status)

    async def _run(self) -> None:
        tries = 0
        while True:
            try:
                async with aiohttp.ClientSession() as session:
                    async with session.ws_connect(self.url, heartbeat=None) as socket:
                        nick = f"justinfan{random.randint(10000, 99999)}"  # noqa: S311
                        await socket.send_str("CAP REQ :twitch.tv/tags")
                        await socket.send_str("PASS SCHMOOPIIE")  # Twitch's anonymous login
                        await socket.send_str(f"NICK {nick}")
                        await socket.send_str(f"JOIN #{self.channel}")
                        tries = 0
                        async for frame in socket:
                            if frame.type != aiohttp.WSMsgType.TEXT:
                                break
                            for line in str(frame.data).split("\r\n"):
                                if not line:
                                    continue
                                if line.startswith("PING"):
                                    await socket.send_str("PONG" + line[4:])
                                    continue
                                if " JOIN #" in line or " 366 " in line:
                                    self._set("live")
                                message = parse_line(line)
                                if message is not None:
                                    self._set("live")
                                    self.on_message(message)
            except asyncio.CancelledError:
                raise
            except (TimeoutError, aiohttp.ClientError, OSError) as error:
                log.info("Twitch chat: %s", error)
            self._set("reconnecting")
            await asyncio.sleep(RETRY_SECONDS[min(tries, len(RETRY_SECONDS) - 1)])
            tries += 1


VIDEO_ID = re.compile(r'"videoId":"([A-Za-z0-9_-]{11})"|watch\?v=([A-Za-z0-9_-]{11})')
YOUTUBE_LOOK_SECONDS = 60  # while no live stream is found, look again this often
YOUTUBE = "https://www.youtube.com"
BROWSER = {"User-Agent": "Mozilla/5.0", "Accept-Language": "en"}
YOUTUBE_VERSION = "2.20240101.00.00"  # used only if the page doesn't say its own


def youtube_video(url: str) -> str:
    """The video id in a live_chat link, or ""."""
    found = re.search(r"[?&]v=([A-Za-z0-9_-]{6,20})", url)
    return found.group(1) if found else ""


async def find_live_video(live_page: str, fetch: Callable[[str], Any] | None = None) -> str:
    """The video id of a channel's stream now, from its public live page (no account,
    no key: the same page anyone opens). "" if it isn't live or can't be read."""
    try:
        if fetch is not None:
            text = await fetch(live_page)
        else:
            timeout = aiohttp.ClientTimeout(total=8)
            async with aiohttp.ClientSession(timeout=timeout, headers=BROWSER) as session:
                async with session.get(live_page) as response:
                    text = await response.text()
    except (TimeoutError, aiohttp.ClientError, OSError, UnicodeDecodeError):
        return ""
    if (
        '"isLive":true' not in text
        and "isLiveNow" not in text
        and '"liveBroadcastDetails"' not in text
    ):
        return ""
    found = VIDEO_ID.search(text)
    return (found.group(1) or found.group(2)) if found else ""


def _initial_data(page: str) -> dict[str, Any]:
    """The JSON YouTube puts in its chat page (ytInitialData), or {}."""
    at = page.find("ytInitialData")
    start = page.find("{", at) if at >= 0 else -1
    if start < 0:
        return {}
    try:
        data, _ = json.JSONDecoder().raw_decode(page, start)
    except ValueError:
        return {}
    return data if isinstance(data, dict) else {}


def _next(continuations: Any) -> tuple[str, int]:
    """The next continuation and how long to wait for it (ms); ("", 0) when chat ended."""
    for entry in continuations or []:
        if not isinstance(entry, dict):
            continue
        for value in entry.values():
            if isinstance(value, dict) and value.get("continuation"):
                return str(value["continuation"]), int(value.get("timeoutMs") or 0)
    return "", 0


def _all_chat(renderer: dict[str, Any]) -> str:
    """The "Live chat" (every message) view, not "Top chat", where the page offers it."""
    try:
        items = renderer["header"]["liveChatHeaderRenderer"]["viewSelector"][
            "sortFilterSubMenuRenderer"
        ]["subMenuItems"]
        return str(items[-1]["continuation"]["reloadContinuationData"]["continuation"])
    except (KeyError, IndexError, TypeError):
        return ""


def _words(runs: Any) -> str:
    parts = []
    for run in runs or []:
        if not isinstance(run, dict):
            continue
        if "text" in run:
            parts.append(str(run["text"]))
        elif isinstance(run.get("emoji"), dict):
            emoji = run["emoji"]
            shortcuts = emoji.get("shortcuts") or []
            if emoji.get("isCustomEmoji") and shortcuts:
                parts.append(str(shortcuts[0]))
            else:
                parts.append(str(emoji.get("emojiId") or (shortcuts[0] if shortcuts else "")))
    return "".join(parts)


def parse_youtube_action(action: Any) -> tuple[str, ChatMessage] | None:
    """(id, message) from one of YouTube's chat actions, or None if it isn't a message."""
    if not isinstance(action, dict):
        return None
    item = (action.get("addChatItemAction") or {}).get("item") or {}
    text_item = item.get("liveChatTextMessageRenderer")
    paid = item.get("liveChatPaidMessageRenderer")
    renderer = text_item or paid
    if not isinstance(renderer, dict):
        return None
    name = str((renderer.get("authorName") or {}).get("simpleText") or "").lstrip("@")
    text = _words((renderer.get("message") or {}).get("runs"))
    if paid:
        amount = str((renderer.get("purchaseAmountText") or {}).get("simpleText") or "")
        text = f"{amount} {text}".strip()
    text = " ".join(text.split())[:MAX_TEXT]
    if not name or not text:
        return None
    message = ChatMessage(name[:40], text, "", time.time(), "youtube")
    return str(renderer.get("id") or f"{name}|{text}"), message


class YouTubeChat:
    """Reads one live stream's chat from YouTube's public chat page, no account, no key."""

    def __init__(
        self,
        video: str,
        on_message: Callable[[ChatMessage], None],
        on_status: Callable[[str], None] = lambda status: None,
        base: str = YOUTUBE,
    ):
        self.video = video
        self.on_message = on_message
        self.on_status = on_status
        self.base = base
        self.status = "connecting"
        self._seen: deque[str] = deque(maxlen=500)
        self._task: asyncio.Task[None] | None = None

    def start(self) -> None:
        if self._task is None:
            self._task = asyncio.create_task(self._run())

    async def stop(self) -> None:
        if self._task is not None:
            self._task.cancel()
            try:
                await self._task
            except asyncio.CancelledError:
                pass
            self._task = None

    def _set(self, status: str) -> None:
        if status != self.status:
            self.status = status
            self.on_status(status)

    def _take(self, actions: Any) -> None:
        for action in actions or []:
            found = parse_youtube_action(action)
            if found is None or found[0] in self._seen:
                continue
            self._seen.append(found[0])
            self.on_message(found[1])

    async def _run(self) -> None:
        tries = 0
        timeout = aiohttp.ClientTimeout(total=15)
        while True:
            try:
                async with aiohttp.ClientSession(timeout=timeout, headers=BROWSER) as session:
                    if await self._follow(session):
                        self._set("ended")
                        return
            except asyncio.CancelledError:
                raise
            except (TimeoutError, aiohttp.ClientError, OSError, ValueError) as error:
                log.info("YouTube chat: %s", error)
            self._set("reconnecting")
            await asyncio.sleep(RETRY_SECONDS[min(tries, len(RETRY_SECONDS) - 1)])
            tries += 1

    async def _follow(self, session: aiohttp.ClientSession) -> bool:
        """Read until the chat ends (True) or something breaks (False)."""
        url = f"{self.base}/live_chat?is_popout=1&v={self.video}"
        async with session.get(url) as response:
            page = await response.text()
        key = re.search(r'"INNERTUBE_API_KEY":"([^"]+)"', page)
        version = re.search(r'"INNERTUBE_CLIENT_VERSION":"([^"]+)"', page)
        renderer = (_initial_data(page).get("contents") or {}).get("liveChatRenderer") or {}
        if not renderer:
            return False
        self._take(renderer.get("actions"))
        continuation, wait = _next(renderer.get("continuations"))
        continuation = _all_chat(renderer) or continuation
        if not continuation:
            return True
        self._set("live")
        address = f"{self.base}/youtubei/v1/live_chat/get_live_chat?prettyPrint=false"
        if key:
            address += f"&key={key.group(1)}"
        context = {
            "client": {
                "clientName": "WEB",
                "clientVersion": version.group(1) if version else YOUTUBE_VERSION,
                "hl": "en",
            }
        }
        while True:
            body = {"context": context, "continuation": continuation}
            async with session.post(address, json=body) as response:
                if response.status != 200:
                    return False
                data = await response.json(content_type=None)
            live = (data.get("continuationContents") or {}).get("liveChatContinuation") or {}
            self._take(live.get("actions"))
            continuation, wait = _next(live.get("continuations"))
            if not continuation:
                return True
            self._set("live")
            await asyncio.sleep(max(1.0, min(10.0, (wait or 2000) / 1000)))


class ChatFeed:
    """The chat the phones see: the last messages, and who to tell about new ones."""

    def __init__(self, send: Callable[[dict[str, Any]], None]):
        self.send = send
        self.recent: deque[ChatMessage] = deque(maxlen=KEEP)
        self.twitch: TwitchChat | None = None
        self.youtube_url = ""
        self.youtube_video = ""  # the live stream's id, once known
        self.youtube: YouTubeChat | None = None
        self._youtube_task: asyncio.Task[None] | None = None
        self.fetch: Callable[[str], Any] | None = None  # tests give a stand-in
        self.youtube_base = YOUTUBE  # tests give a stand-in
        self.flush_seconds = FLUSH_SECONDS  # 0 sends each message at once (tests)
        self._pending: list[ChatMessage] = []
        self._flush_timer: asyncio.TimerHandle | None = None

    @property
    def status(self) -> str:
        return self.twitch.status if self.twitch is not None else "off"

    @property
    def youtube_status(self) -> str:
        if not self.youtube_url:
            return "off"
        if self.youtube is None:
            return "waiting"  # not live yet: the laptop looks every minute
        return self.youtube.status

    def info(self) -> dict[str, Any]:
        return {
            "twitch": self.twitch.channel if self.twitch else "",
            "status": self.status,
            "youtube": self.youtube_url,
            "youtubeStatus": self.youtube_status,
            "messages": [message.to_dict() for message in self.recent],
        }

    async def use(self, twitch: str, youtube: str) -> None:
        """Follow these channels (from Settings). The same channel keeps its link."""
        self.youtube_url = youtube_chat_url(youtube) if youtube else ""
        if self._youtube_task is not None:
            self._youtube_task.cancel()
            self._youtube_task = None
        await self._read_youtube(youtube_video(self.youtube_url))
        if self.youtube_url.endswith("/live"):  # a channel: find its stream when live
            self._youtube_task = asyncio.create_task(self._watch_youtube(self.youtube_url))
        channel = twitch_channel(twitch) if twitch else ""
        if self.twitch is not None and self.twitch.channel != channel:
            await self.twitch.stop()
            self.twitch = None
            self.recent.clear()
        if channel and self.twitch is None:
            self.twitch = TwitchChat(channel, self._message, self._status)
            self.twitch.start()
        self.send({"type": "chat", **self.info()})

    async def _read_youtube(self, video: str) -> None:
        """Read this stream's chat (or none, for "")."""
        if video == self.youtube_video and (self.youtube is not None or not video):
            return
        if self.youtube is not None:
            await self.youtube.stop()
            self.youtube = None
        self.youtube_video = video
        if video:
            self.youtube = YouTubeChat(
                video, self._message, self._youtube_status, base=self.youtube_base
            )
            self.youtube.start()

    async def _watch_youtube(self, live_page: str) -> None:
        while True:
            video = await find_live_video(live_page, self.fetch)
            ended = self.youtube is not None and self.youtube.status == "ended"
            if video and (video != self.youtube_video or ended):
                if ended:
                    self.youtube_video = ""  # the same stream came back: read it again
                await self._read_youtube(video)
                self.send({"type": "chat", "youtubeStatus": self.youtube_status})
            await asyncio.sleep(YOUTUBE_LOOK_SECONDS)

    def _message(self, message: ChatMessage) -> None:
        """A new message: kept, and sent in the next bundle. Bundles keep a raid of
        thousands from crowding out the deck's own messages on the way to the phones."""
        self.recent.append(message)
        self._pending.append(message)
        if self.flush_seconds <= 0:
            self._flush()
        elif self._flush_timer is None:
            self._flush_timer = asyncio.get_running_loop().call_later(
                self.flush_seconds, self._flush
            )

    def _flush(self) -> None:
        self._flush_timer = None
        bundle, self._pending = self._pending[-BUNDLE:], []
        if bundle:
            self.send({"type": "chat", "new": [message.to_dict() for message in bundle]})

    def _status(self, status: str) -> None:
        self.send({"type": "chat", "status": status})

    def _youtube_status(self, status: str) -> None:
        self.send({"type": "chat", "youtubeStatus": status})

    async def stop(self) -> None:
        if self._flush_timer is not None:
            self._flush_timer.cancel()
            self._flush_timer = None
        self._pending = []
        if self._youtube_task is not None:
            self._youtube_task.cancel()
            self._youtube_task = None
        if self.youtube is not None:
            await self.youtube.stop()
            self.youtube = None
            self.youtube_video = ""
        if self.twitch is not None:
            await self.twitch.stop()
