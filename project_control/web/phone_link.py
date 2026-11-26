"""The live link with phones: the phone page, signed messages, and pairing by typed code.

Part of `Server` (web/server.py): a mixin that uses the server's shared state
(self.hub, self.phones, self.token, self.allowed_hosts, ...).
"""

import asyncio
import hmac
import json
import logging
import secrets
import time
from collections.abc import Callable
from dataclasses import dataclass, field
from typing import Any

from aiohttp import WSMsgType, web

from project_control import APP_NAME
from project_control.constants import (
    PAIR_CODE_MAX_WRONG,
    PAIR_CODE_SECONDS,
    PHONE_FILES,
    PHONE_PAGES,
)
from project_control.link.protocol import MAX_MESSAGE_BYTES, VERSION, PhoneLink, Refused

log = logging.getLogger(__name__)
QUEUE_LIMIT = 1000  # messages waiting for one phone
TICK_SECONDS = 10.0  # "still here" to each phone; it gives up after 25 s of silence
MAX_LINKS = 24  # open phone links at once: plenty for real phones, a wall for a flood


@dataclass
class Waiting:
    """A phone that typed the right code and waits for the laptop to say yes."""

    id: str
    name: str
    send: Callable[[dict[str, Any]], None]
    approved: asyncio.Future[bool] = field(
        default_factory=lambda: asyncio.get_running_loop().create_future()
    )


class PhoneLinkRoutes:
    """The live link with phones: the phone page, signed messages, and pairing by typed code."""

    def new_code(self) -> str:
        self._code = f"{secrets.randbelow(10**6):06d}"
        self._code_until = self._clock() + PAIR_CODE_SECONDS
        self._wrong_codes = 0
        return self._code

    def _code_matches(self, code: Any) -> str | None:
        """None if the code is right, else what to tell the phone."""
        if not self._code or self._clock() > self._code_until:
            return "There's no code on the laptop right now. Open Setup and press Pair a phone."
        if self._wrong_codes >= PAIR_CODE_MAX_WRONG:
            return "Too many wrong codes. Make a new code on the laptop."
        if isinstance(code, str) and hmac.compare_digest(code, self._code):
            self._code = ""  # one phone per code
            return None
        self._wrong_codes += 1
        return "That code didn't match. Check the laptop and try again."

    async def _phone_manifest(self, request: web.Request) -> web.StreamResponse:
        """The phone's "Add to Home screen": the deck's name and icon, full screen."""
        body = {
            "name": APP_NAME,
            "short_name": APP_NAME,
            "start_url": "/",
            "display": "standalone",
            "orientation": "any",
            "background_color": "#0E0E0F",
            "theme_color": "#0E0E0F",
            "icons": [{"src": "/icon-192.png", "sizes": "192x192", "type": "image/png"}],
        }
        return web.json_response(body, content_type="application/manifest+json")

    async def _phone_file(self, request: web.Request) -> web.StreamResponse:
        name, kind = PHONE_PAGES[request.path]
        return web.FileResponse(PHONE_FILES / name, headers={"Content-Type": kind})

    async def _live(self, request: web.Request) -> web.StreamResponse:
        origin = request.headers.get("Origin", "")
        if origin.removeprefix("http://") not in self.allowed_hosts:
            raise web.HTTPForbidden(text="Wrong origin.")
        open_links = getattr(self, "_open_links", 0)
        if open_links >= MAX_LINKS:
            raise web.HTTPServiceUnavailable(text="Too many phones at once.")
        self._open_links = open_links + 1
        try:
            return await self._live_link(request)
        finally:
            self._open_links -= 1

    async def _live_link(self, request: web.Request) -> web.StreamResponse:
        socket = web.WebSocketResponse(heartbeat=15, max_msg_size=MAX_MESSAGE_BYTES * 2)
        await socket.prepare(request)

        # Bounded: a phone that stops reading can't make the laptop hold messages forever.
        queue: asyncio.Queue[dict[str, Any]] = asyncio.Queue(maxsize=QUEUE_LIMIT)

        async def write() -> None:
            while True:
                message = await queue.get()
                try:
                    await socket.send_str(json.dumps(message, ensure_ascii=False))
                except ConnectionError:
                    pass
                finally:
                    queue.task_done()

        writer = asyncio.create_task(write())

        async def tick() -> None:
            # A small "still here" now and then: a phone that hears nothing for a while knows
            # the Wi-Fi dropped, even when the link never closed cleanly.
            while True:
                await asyncio.sleep(TICK_SECONDS)
                send({"v": VERSION, "type": "tick"})

        ticker = asyncio.create_task(tick())

        def send(message: dict[str, Any]) -> None:
            try:
                queue.put_nowait(message)
            except asyncio.QueueFull:
                log.warning("A phone isn't reading its messages: one dropped")

        link = PhoneLink(self.phones.secret_for)
        send({**link.hello(), "app": APP_NAME})
        hub_id: int | None = None
        tasks: set[asyncio.Task[None]] = set()

        async def answer(message: dict[str, Any]) -> None:
            try:
                reply = await self.hub.handle(message, send)
            except Exception:  # never leave a tap unanswered: the phone would wait forever
                log.exception("A phone message failed: %s", message.get("type"))
                reply = {
                    "v": VERSION,
                    "type": "ack",
                    "n": message.get("n"),
                    "ok": False,
                    "toast": "That didn't work. Try again.",
                }
            if reply is not None:
                send(reply)

        try:
            async for frame in socket:
                if frame.type is not WSMsgType.TEXT:
                    continue
                if hub_id is None and await self._maybe_pair(frame.data, send, request):
                    continue
                try:
                    message = link.open(frame.data)
                except Refused as refusal:
                    send(refusal.message())
                    if refusal.fatal:
                        break
                    continue
                if message["type"] == "join":
                    assert link.phone_id is not None
                    device = message.get("device")
                    if isinstance(device, str):  # the phone's own name, if it knows it
                        model = message.get("model")
                        self.phones.use_device_name(
                            link.phone_id, device, model if isinstance(model, str) else ""
                        )
                    kind = "tablet" if message.get("tablet") is True else "phone"
                    self.phones.mark_joined(link.phone_id, kind)
                    hub_id = self.hub.add_phone(send)
                    self._sockets.setdefault(link.phone_id, set()).add(socket)
                    continue
                task = asyncio.create_task(answer(message))
                tasks.add(task)
                task.add_done_callback(tasks.discard)
        finally:
            if hub_id is not None:
                self.hub.remove_phone(hub_id)
            if link.phone_id is not None:
                self._sockets.get(link.phone_id, set()).discard(socket)
                self.last_seen[link.phone_id] = time.time()
            try:
                await asyncio.wait_for(queue.join(), 1.0)
            except TimeoutError:
                pass
            writer.cancel()
            ticker.cancel()
            for task in tasks:
                task.cancel()
            await socket.close()
        return socket

    async def _maybe_pair(self, raw: str, send: Callable[[dict[str, Any]], None], request) -> bool:
        """Handle an unsigned typed-code pairing request. True if it was one."""
        try:
            message = json.loads(raw)
        except ValueError:
            return False
        if not isinstance(message, dict) or message.get("type") != "pair":
            return False
        problem = self._code_matches(message.get("code"))
        if problem is not None:
            send({"v": VERSION, "type": "refused", "kind": "code", "text": problem})
            return True
        name = str(message.get("name") or "Phone")[:40]
        waiting = Waiting(secrets.token_urlsafe(6), name, send)
        self._waiting[waiting.id] = waiting
        send({"v": VERSION, "type": "pair_wait", "text": "Now say yes on the laptop."})
        try:
            approved = await asyncio.wait_for(asyncio.shield(waiting.approved), PAIR_CODE_SECONDS)
        except TimeoutError:
            approved = False
        finally:
            self._waiting.pop(waiting.id, None)
        if not approved:
            send({"v": VERSION, "type": "refused", "kind": "code", "text": "The laptop said no."})
            return True
        phone = self.phones.add(name)
        # Plain Wi-Fi carries this once. The QR code never puts the secret on the network.
        send({"v": VERSION, "type": "paired", "phone": phone.id, "secret": phone.secret})
        return True

    def close_phone(self, phone_id: str) -> None:
        for socket in list(self._sockets.pop(phone_id, set())):
            asyncio.ensure_future(socket.close())
