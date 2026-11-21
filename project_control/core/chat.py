"""Live chat on the phone, with no account and no key.

Twitch: its public chat server lets anyone read a channel's chat anonymously (a "justinfan"
name, read-only). The laptop reads it and passes each message to the phones as plain text.
Nothing is sent to Twitch but the channel's name, and the app can never write in chat.

YouTube has no way to read chat without its account-based API, so the phone opens
YouTube's own chat page instead (see youtube_chat_url).

Chat goes from Twitch to this laptop and the person's phones, and nowhere else.
"""

from __future__ import annotations

import asyncio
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
            headers = {"User-Agent": "Mozilla/5.0", "Accept-Language": "en"}
            timeout = aiohttp.ClientTimeout(total=8)
            async with aiohttp.ClientSession(timeout=timeout, headers=headers) as session:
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


class ChatFeed:
    """The chat the phones see: the last messages, and who to tell about new ones."""

    def __init__(self, send: Callable[[dict[str, Any]], None]):
        self.send = send
        self.recent: deque[ChatMessage] = deque(maxlen=KEEP)
        self.twitch: TwitchChat | None = None
        self.youtube_url = ""
        self.youtube_video = ""  # the live stream's id: its chat shows inside the deck
        self._youtube_task: asyncio.Task[None] | None = None
        self.fetch: Callable[[str], Any] | None = None  # tests give a stand-in

    @property
    def status(self) -> str:
        return self.twitch.status if self.twitch is not None else "off"

    def info(self) -> dict[str, Any]:
        return {
            "twitch": self.twitch.channel if self.twitch else "",
            "status": self.status,
            "youtube": self.youtube_url,
            "youtubeEmbed": (
                f"https://www.youtube.com/live_chat?v={self.youtube_video}"
                if self.youtube_video
                else ""
            ),
            "messages": [message.to_dict() for message in self.recent],
        }

    async def use(self, twitch: str, youtube: str) -> None:
        """Follow these channels (from Settings). The same channel keeps its link."""
        self.youtube_url = youtube_chat_url(youtube) if youtube else ""
        self.youtube_video = youtube_video(self.youtube_url)
        if self._youtube_task is not None:
            self._youtube_task.cancel()
            self._youtube_task = None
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

    async def _watch_youtube(self, live_page: str) -> None:
        while True:
            video = await find_live_video(live_page, self.fetch)
            if video != self.youtube_video:
                self.youtube_video = video
                self.send({"type": "chat", **self.info()})
            await asyncio.sleep(YOUTUBE_LOOK_SECONDS)

    def _message(self, message: ChatMessage) -> None:
        self.recent.append(message)
        self.send({"type": "chat", "new": [message.to_dict()]})

    def _status(self, status: str) -> None:
        self.send({"type": "chat", "status": status})

    async def stop(self) -> None:
        if self._youtube_task is not None:
            self._youtube_task.cancel()
            self._youtube_task = None
        if self.twitch is not None:
            await self.twitch.stop()
