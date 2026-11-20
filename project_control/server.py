"""The laptop's web server: the phone page, the live link, and the laptop-only Setup page.

Security (docs/architecture.md, "Security"):
- It answers only to its own addresses (Host check) and to its own pages (Origin check),
  so a website open in a browser can't reach it.
- Every phone message after pairing is signed and numbered (protocol.PhoneLink).
- Setup answers only on this laptop, with a token the app prints, and only to forms it
  served itself.
- Pairing by QR code: the secret is after the "#", which browsers never send over the
  network. Pairing by typed code: the laptop must approve the phone.
"""

import asyncio
import dataclasses
import hmac
import io
import json
import logging
import secrets
import time
from collections.abc import Callable
from dataclasses import dataclass, field
from html import escape
from pathlib import Path
from typing import Any

import qrcode
import qrcode.image.svg
from aiohttp import WSMsgType, web

from project_control import APP_NAME, __version__
from project_control.buildinfo import build_info
from project_control.hub import Hub
from project_control.icon import ico_bytes
from project_control.micguard import calibrate
from project_control.net import is_this_computer
from project_control.pairing import PairedPhones
from project_control.protocol import MAX_MESSAGE_BYTES, VERSION, PhoneLink, Refused
from project_control.settings import SettingsError, parse

log = logging.getLogger(__name__)

PHONE_FILES = Path(__file__).resolve().parent / "phone"
DESKTOP_FILES = Path(__file__).resolve().parent / "desktop"
PHONE_PAGES = {
    "/": ("index.html", "text/html"),
    "/app.js": ("app.js", "text/javascript"),
    "/sign.js": ("sign.js", "text/javascript"),
    "/app.css": ("app.css", "text/css"),
    "/logo.svg": ("logo.svg", "image/svg+xml"),
    "/dock.js": ("dock.js", "text/javascript"),
}
CODE_SECONDS = 300
MAX_WRONG_CODES = 10


@dataclass
class Waiting:
    """A phone that typed the right code and waits for the laptop to say yes."""

    id: str
    name: str
    send: Callable[[dict[str, Any]], None]
    approved: asyncio.Future[bool] = field(
        default_factory=lambda: asyncio.get_running_loop().create_future()
    )


class Server:
    def __init__(
        self,
        hub: Hub,
        phones: PairedPhones,
        *,
        token: str = "",
        clock: Callable[[], float] = time.monotonic,
    ):
        self.hub = hub
        self.phones = phones
        # The laptop's own key to Setup and the OBS dock. The app keeps it in a file, so
        # the dock's address in OBS keeps working after a restart.
        self.token = token or secrets.token_urlsafe(16)
        self.allowed_hosts: set[str] = set()
        self.phone_address = ""  # like http://192.168.1.23:8765, set by serve()
        self._clock = clock
        self._code = ""
        self._code_until = 0.0
        self._wrong_codes = 0
        self._waiting: dict[str, Waiting] = {}
        self._sockets: dict[str, set[web.WebSocketResponse]] = {}
        self.port = 0
        self.window_profile: Path | None = None
        self._icon: bytes | None = None  # the app window's own Edge profile
        self.mic_seconds = 5.0
        self._quiet: list[float] = []
        self.app = self._build()

    # The typed code

    def new_code(self) -> str:
        self._code = f"{secrets.randbelow(10**6):06d}"
        self._code_until = self._clock() + CODE_SECONDS
        self._wrong_codes = 0
        return self._code

    def _code_matches(self, code: Any) -> str | None:
        """None if the code is right, else what to tell the phone."""
        if not self._code or self._clock() > self._code_until:
            return "There's no code on the laptop right now. Open Setup and press Pair a phone."
        if self._wrong_codes >= MAX_WRONG_CODES:
            return "Too many wrong codes. Make a new code on the laptop."
        if isinstance(code, str) and hmac.compare_digest(code, self._code):
            self._code = ""  # one phone per code
            return None
        self._wrong_codes += 1
        return "That code didn't match. Check the laptop and try again."

    # Building the app

    def _build(self) -> web.Application:
        @web.middleware
        async def guard(request: web.Request, handler: Any) -> web.StreamResponse:
            if request.host not in self.allowed_hosts:
                raise web.HTTPForbidden(text="Wrong address.")
            response = await handler(request)
            if not response.prepared:
                response.headers["Content-Security-Policy"] = (
                    "default-src 'self'; "
                    f"connect-src 'self' ws://{request.host}; "
                    "img-src 'self' data:; style-src 'self'; form-action 'self'; "
                    "frame-ancestors 'none'"
                )
                response.headers["X-Content-Type-Options"] = "nosniff"
                response.headers["Referrer-Policy"] = "no-referrer"
                response.headers["Cache-Control"] = "no-store"
            return response

        app = web.Application(middlewares=[guard], client_max_size=64 * 1024)
        for path in PHONE_PAGES:
            app.router.add_get(path, self._phone_file)
        app.router.add_get("/live", self._live)
        app.router.add_get("/setup", self._setup_page)
        app.router.add_post("/setup/pair", self._setup_pair)
        app.router.add_post("/setup/code", self._setup_code)
        app.router.add_post("/setup/approve", self._setup_approve)
        app.router.add_post("/setup/remove", self._setup_remove)
        app.router.add_post("/setup/mic", self._setup_mic)
        app.router.add_get("/dock", self._dock_page)
        app.router.add_get("/dock/state", self._dock_state)
        app.router.add_post("/dock/do", self._dock_do)
        app.router.add_get("/favicon.ico", self._favicon)
        app.router.add_get("/app", self._app_page)
        app.router.add_get("/app/{name}", self._app_file)
        app.router.add_get("/api/state", self._api_state)
        app.router.add_post("/api/do", self._api_do)
        return app

    async def _phone_file(self, request: web.Request) -> web.StreamResponse:
        name, kind = PHONE_PAGES[request.path]
        return web.FileResponse(PHONE_FILES / name, headers={"Content-Type": kind})

    # The live link

    async def _live(self, request: web.Request) -> web.StreamResponse:
        origin = request.headers.get("Origin", "")
        if origin.removeprefix("http://") not in self.allowed_hosts:
            raise web.HTTPForbidden(text="Wrong origin.")
        socket = web.WebSocketResponse(heartbeat=15, max_msg_size=MAX_MESSAGE_BYTES * 2)
        await socket.prepare(request)

        queue: asyncio.Queue[dict[str, Any]] = asyncio.Queue()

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
        send = queue.put_nowait
        link = PhoneLink(self.phones.secret_for)
        send({**link.hello(), "app": APP_NAME})
        hub_id: int | None = None
        tasks: set[asyncio.Task[None]] = set()

        async def answer(message: dict[str, Any]) -> None:
            reply = await self.hub.handle(message)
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
                    hub_id = self.hub.add_phone(send)
                    assert link.phone_id is not None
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
            try:
                await asyncio.wait_for(queue.join(), 1.0)
            except TimeoutError:
                pass
            writer.cancel()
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
            approved = await asyncio.wait_for(asyncio.shield(waiting.approved), CODE_SECONDS)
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

    # Setup, on the laptop only

    def _check_laptop(self, request: web.Request, token: Any) -> None:
        if not is_this_computer(request.remote):
            raise web.HTTPForbidden(text="Setup opens on the laptop only.")
        if not isinstance(token, str) or not hmac.compare_digest(token, self.token):
            raise web.HTTPForbidden(
                text="This address is missing its key. Open Setup from the app."
            )

    async def _form(self, request: web.Request) -> dict[str, str]:
        origin = request.headers.get("Origin", "")
        if origin.removeprefix("http://") not in self.allowed_hosts:
            raise web.HTTPForbidden(text="Wrong origin.")
        form = await request.post()
        values = {k: v for k, v in form.items() if isinstance(v, str)}
        self._check_laptop(request, values.get("t"))
        return values

    async def _setup_page(self, request: web.Request) -> web.StreamResponse:
        self._check_laptop(request, request.query.get("t"))
        return self._page(self._setup_body())

    async def _setup_pair(self, request: web.Request) -> web.StreamResponse:
        values = await self._form(request)
        phone = self.phones.add(values.get("name", "") or "Phone")
        link = f"{self.phone_address}/#p={phone.id}&s={phone.secret}"
        body = f"""
<h1>Scan this with the phone's camera</h1>
<p class="warn">Don't show this window on stream: anyone who scans it can press your keys.</p>
<div class="qr">{qr_svg(link)}</div>
<p>The phone must be on the same Wi-Fi as this laptop.</p>
<p><a href="/setup?t={self.token}">Done</a></p>"""
        return self._page(body)

    async def _setup_code(self, request: web.Request) -> web.StreamResponse:
        await self._form(request)
        code = self.new_code()
        body = f"""
<h1>Type this on the phone</h1>
<p>On the phone, open <code>{escape(self.phone_address)}</code> and type</p>
<p class="code">{code[:3]} {code[3:]}</p>
<p>It works once, for 5 minutes. Then come back here to say yes.</p>
<p><a href="/setup?t={self.token}">Back to Setup</a></p>"""
        return self._page(body)

    async def _setup_approve(self, request: web.Request) -> web.StreamResponse:
        values = await self._form(request)
        waiting = self._waiting.get(values.get("id", ""))
        if waiting is not None and not waiting.approved.done():
            waiting.approved.set_result(values.get("answer") == "yes")
        raise web.HTTPSeeOther(f"/setup?t={self.token}")

    async def _setup_remove(self, request: web.Request) -> web.StreamResponse:
        values = await self._form(request)
        phone_id = values.get("id", "")
        if self.phones.remove(phone_id):
            self.close_phone(phone_id)
        raise web.HTTPSeeOther(f"/setup?t={self.token}")

    def _setup_body(self) -> str:
        t = escape(self.token)
        hidden = f'<input type="hidden" name="t" value="{t}">'
        state = self.hub.state_message()
        if state.get("obs") == "connected":
            scene = escape(str(state.get("scene", "")))
            obs = f'<p class="ok">Connected. On air: <b>{scene}</b></p>'
        else:
            obs = f'<p class="bad">{escape(str(state.get("text", "")))}</p>'
        waiting = "".join(
            f"""<div class="row"><span>A phone called <b>{escape(w.name)}</b> typed the code.</span>
<form method="post" action="/setup/approve">{hidden}
<input type="hidden" name="id" value="{escape(w.id)}">
<button name="answer" value="yes">Yes, pair it</button>
<button name="answer" value="no" class="quiet">No</button></form></div>"""
            for w in self._waiting.values()
        )
        phones = (
            "".join(
                f"""<div class="row"><span>{escape(p.name)}</span>
<form method="post" action="/setup/remove">{hidden}
<input type="hidden" name="id" value="{escape(p.id)}">
<button class="quiet">Remove</button></form></div>"""
                for p in self.phones.all()
            )
            or '<p class="note">None yet.</p>'
        )
        dock = escape(self.dock_url)
        return f"""
<header class="brand"><img src="/logo.svg" alt="" width="40" height="40">
<h1>{escape(APP_NAME)}</h1><span class="note">stream controller</span></header>
{f'<section class="card attention"><h2>Waiting for you</h2>{waiting}</section>' if waiting else ""}
<section class="card"><h2>OBS</h2>{obs}
<p class="note">Phones connected now: {self.hub.phone_count}</p></section>
<section class="card"><h2>Pair a phone</h2>
<form method="post" action="/setup/pair" class="stack">{hidden}
<label>Phone name <input name="name" maxlength="40" value="Phone"></label>
<button>Show QR code</button></form>
<form method="post" action="/setup/code">{hidden}
<button class="quiet">Camera can't read it? Use a code</button></form></section>
<section class="card"><h2>Paired phones</h2>{phones}</section>
<section class="card"><h2>Mic Guard</h2>
<p>Warns on the phone when you talk while your mic is muted. Set it for your mic once.</p>
<p class="note">Warning level now: {self.hub.settings.mic_guard.threshold_db:g} dB</p>
<form method="post" action="/setup/mic">{hidden}<button>Check my mic</button></form></section>
<section class="card"><h2>Panic and Undo in OBS</h2>
<p>Add a panel to OBS with Panic, Undo and Mic Guard. No plugin needed:</p>
<ol><li>In OBS: <b>Docks</b> › <b>Custom Browser Docks…</b></li>
<li>Name: anything. URL: <code class="copy">{dock}</code></li>
<li>Press <b>Apply</b>, then place the panel where you like.</li></ol>
<p class="note">On this laptop, Ctrl+Alt+P is Panic and Ctrl+Alt+U is Undo, from any window.</p>
</section>
<p><a href="/setup?t={t}">Refresh</a></p>"""

    # The mic check: Mic Guard learns this room and this voice

    async def _setup_mic(self, request: web.Request) -> web.StreamResponse:
        values = await self._form(request)
        live = self.hub.live
        t = escape(self.token)
        hidden = f'<input type="hidden" name="t" value="{t}">'
        back = f'<p><a href="/setup?t={t}">Back to Setup</a></p>'
        if live is None or live.mic is None:
            return self._page(
                f"<h1>Check my mic</h1><p>Open OBS first, with your mic in it.</p>{back}"
            )
        step = values.get("step", "start")
        seconds = f"{self.mic_seconds:g}"
        if step == "start":
            body = f"""<h1>Check my mic</h1>
<p>Mic Guard learns how quiet your room is and how loud you talk, using
<b>{escape(live.mic)}</b> in OBS. Nothing is recorded: only the level is read.</p>
<form method="post" action="/setup/mic">{hidden}
<input type="hidden" name="step" value="quiet">
<button>Step 1: stay quiet for {seconds} seconds</button></form>{back}"""
            return self._page(body)
        if step == "quiet":
            self._quiet = await live.listen(self.mic_seconds)
            body = f"""<h1>Check my mic</h1><p class="ok">Got the quiet room.</p>
<form method="post" action="/setup/mic">{hidden}
<input type="hidden" name="step" value="talk">
<button>Step 2: talk normally for {seconds} seconds</button></form>
<p class="note">Press it, then talk the way you do on stream, until the page changes.</p>{back}"""
            return self._page(body)
        talking = await live.listen(self.mic_seconds)
        result = calibrate(self._quiet, talking)
        self._quiet = []
        if not result.usable:
            body = f"""<h1>Check my mic</h1><p class="bad">{escape(result.reason)}</p>
<p>Check the mic is the one OBS uses, move closer to it, and try again.</p>
<form method="post" action="/setup/mic">{hidden}
<input type="hidden" name="step" value="quiet">
<button>Try again</button></form>{back}"""
            return self._page(body)
        settings = self.hub.settings
        mic_guard = dataclasses.replace(
            settings.mic_guard, threshold_db=round(result.threshold_db, 1)
        )
        self.hub.change_settings(dataclasses.replace(settings, mic_guard=mic_guard))
        body = f"""<h1>Check my mic</h1>
<p class="ok">Done. Mic Guard is set for your mic and room.</p>
<p class="note">Quiet room {result.quiet_db:.0f} dB, your voice {result.talk_db:.0f} dB,
warning from {result.threshold_db:.0f} dB.</p>{back}"""
        return self._page(body)

    # The OBS dock: a panel inside OBS, served to this laptop only

    @property
    def dock_url(self) -> str:
        return f"http://127.0.0.1:{self.port}/dock?t={self.token}"

    async def _dock_page(self, request: web.Request) -> web.StreamResponse:
        self._check_laptop(request, request.query.get("t"))
        html = f"""<!doctype html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{escape(APP_NAME)}</title>
<link rel="stylesheet" href="/app.css"></head>
<body class="dock">
<div class="dock-head"><img src="/logo.svg" alt="" width="20" height="20">
<span id="dockTally" class="tally off">Connecting…</span></div>
<p id="dockScene" class="note"></p>
<p id="dockMic"></p>
<p id="dockAlert" class="dock-alert" role="alert" hidden></p>
<div class="dock-buttons">
<button id="dockPanic" class="panic" type="button">Panic</button>
<button id="dockUndo" class="quiet" type="button" disabled>Undo</button></div>
<p id="dockNote" class="note" role="status"></p>
<script src="/dock.js"></script></body></html>"""
        return web.Response(text=html, content_type="text/html")

    async def _dock_state(self, request: web.Request) -> web.StreamResponse:
        self._check_laptop(request, request.query.get("t"))
        state = self.hub.state_message()
        alerts = list(self.hub.live.alerts.values()) if self.hub.live else []
        return web.json_response(
            {**state, "alerts": alerts, "phones": self.hub.phone_count, "app": APP_NAME}
        )

    async def _dock_do(self, request: web.Request) -> web.StreamResponse:
        origin = request.headers.get("Origin", "")
        if origin.removeprefix("http://") not in self.allowed_hosts:
            raise web.HTTPForbidden(text="Wrong origin.")
        try:
            body = await request.json()
        except ValueError as error:
            raise web.HTTPBadRequest(text="Not JSON.") from error
        if not isinstance(body, dict):
            raise web.HTTPBadRequest(text="Not an object.")
        self._check_laptop(request, body.get("t"))
        what = body.get("what")
        if what == "panic":
            outcome = await self.hub.panic()
        elif what == "undo":
            outcome = await self.hub.undo()
        else:
            raise web.HTTPBadRequest(text="Unknown.")
        return web.json_response({"ok": outcome.ok, "text": outcome.text})

    def _page(self, body: str) -> web.Response:
        html = f"""<!doctype html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{escape(APP_NAME)} Setup</title>
<link rel="stylesheet" href="/app.css"></head>
<body class="laptop">{body}</body></html>"""
        return web.Response(text=html, content_type="text/html")

    # Serving

    async def serve(self, addresses: list[str], first_port: int = 8765) -> web.AppRunner:
        """Listen on this computer and its home-network addresses only, never everywhere."""
        hosts = list(dict.fromkeys(["127.0.0.1", *addresses]))
        last_error: OSError | None = None
        for port in range(first_port, first_port + 10):
            runner = web.AppRunner(self.app, access_log=None)
            await runner.setup()
            try:
                for host in hosts:
                    await web.TCPSite(runner, host, port).start()
            except OSError as error:
                last_error = error
                await runner.cleanup()
                continue
            self.allowed_hosts.update(f"{h}:{port}" for h in [*hosts, "localhost"])
            # The home-network address the system would use first (lan_addresses puts it
            # first); this laptop's own address only when there is no network.
            phone_host = addresses[0] if addresses else "127.0.0.1"
            self.phone_address = f"http://{phone_host}:{port}"
            self.port = port
            return runner
        raise OSError(f"No free port for the phone page: {last_error}")

    # The desktop app window (project_control/desktop/), on this laptop only

    @property
    def app_url(self) -> str:
        return f"http://127.0.0.1:{self.port}/app?t={self.token}"

    async def _favicon(self, request: web.Request) -> web.StreamResponse:
        if self._icon is None:
            self._icon = ico_bytes((16, 32, 48, 64, 256))
        return web.Response(body=self._icon, content_type="image/x-icon")

    async def _app_page(self, request: web.Request) -> web.StreamResponse:
        self._check_laptop(request, request.query.get("t"))
        page = (DESKTOP_FILES / "index.html").read_text(encoding="utf-8")
        return web.Response(
            text=page.replace("{{APP_NAME}}", escape(APP_NAME)), content_type="text/html"
        )

    async def _app_file(self, request: web.Request) -> web.StreamResponse:
        name = request.match_info["name"]
        kinds = {"desktop.css": "text/css", "desktop.js": "text/javascript"}
        if name not in kinds or not is_this_computer(request.remote):
            raise web.HTTPNotFound()
        return web.FileResponse(DESKTOP_FILES / name, headers={"Content-Type": kinds[name]})

    async def _api_state(self, request: web.Request) -> web.StreamResponse:
        self._check_laptop(request, request.query.get("t"))
        hub = self.hub
        live = hub.live
        mic_guard = hub.settings.mic_guard
        return web.json_response(
            {
                "app": APP_NAME,
                "version": __version__,
                "build": build_info(),
                "state": hub.state_message(),
                "alerts": list(live.alerts.values()) if live else [],
                "phonesConnected": hub.phone_count,
                "phones": [
                    {"id": p.id, "name": p.name, "paired": p.paired_at} for p in self.phones.all()
                ],
                "waiting": [{"id": w.id, "name": w.name} for w in self._waiting.values()],
                "deck": hub.deck_message(),
                "micGuard": {
                    "on": mic_guard.on,
                    "thresholdDb": mic_guard.threshold_db,
                    "mic": live.mic if live else None,
                },
                "dockUrl": self.dock_url,
                "settings": hub.settings.to_dict(),
                "phoneAddress": self.phone_address,
            }
        )

    async def _api_do(self, request: web.Request) -> web.StreamResponse:
        body = await self._json_body(request)
        what = body.get("what")
        hub = self.hub
        if what == "panic":
            outcome = await hub.panic()
            return web.json_response({"ok": outcome.ok, "text": outcome.text})
        if what == "undo":
            outcome = await hub.undo()
            return web.json_response({"ok": outcome.ok, "text": outcome.text})
        if what == "pair":
            phone = self.phones.add(str(body.get("name") or "Phone")[:40])
            link = f"{self.phone_address}/#p={phone.id}&s={phone.secret}"
            return web.json_response({"ok": True, "qr": qr_svg(link), "name": phone.name})
        if what == "code":
            return web.json_response(
                {"ok": True, "code": self.new_code(), "address": self.phone_address}
            )
        if what == "approve":
            waiting = self._waiting.get(str(body.get("id", "")))
            if waiting is not None and not waiting.approved.done():
                waiting.approved.set_result(body.get("answer") == "yes")
            return web.json_response({"ok": True})
        if what == "remove":
            phone_id = str(body.get("id", ""))
            removed = self.phones.remove(phone_id)
            if removed:
                self.close_phone(phone_id)
            return web.json_response({"ok": removed, "text": "Removed" if removed else "Not found"})
        if what == "mic_guard_on":
            settings = hub.settings
            mic_guard = dataclasses.replace(settings.mic_guard, on=bool(body.get("on")))
            hub.change_settings(dataclasses.replace(settings, mic_guard=mic_guard))
            return web.json_response({"ok": True})
        if what == "obs_lists":
            return web.json_response({"ok": True, **await hub.obs_lists()})
        if what == "save_deck":
            return web.json_response(self._save_deck(body.get("pages"), body.get("panic")))
        if what in ("mic_quiet", "mic_talk"):
            return web.json_response(await self._mic_step(what))
        raise web.HTTPBadRequest(text="Unknown.")

    def _save_deck(self, pages: Any, panic: Any) -> dict[str, Any]:
        """The editor's whole deck, checked exactly like the settings file, then saved."""
        data = self.hub.settings.to_dict()
        data["pages"] = pages
        data["panic"] = panic
        try:
            settings = parse(data)
        except SettingsError as error:
            return {"ok": False, "text": "Not saved: " + "; ".join(error.problems[:3])}
        self.hub.change_settings(settings)
        return {"ok": True, "text": "Saved. Your phone has the new deck."}

    async def _mic_step(self, step: str) -> dict[str, Any]:
        live = self.hub.live
        if live is None or live.mic is None:
            return {"ok": False, "text": "Open OBS first, with your mic in it."}
        if step == "mic_quiet":
            self._quiet = await live.listen(self.mic_seconds)
            return {"ok": True, "text": "Got the quiet room."}
        result = calibrate(self._quiet, await live.listen(self.mic_seconds))
        self._quiet = []
        if not result.usable:
            return {"ok": False, "text": result.reason}
        settings = self.hub.settings
        threshold = round(result.threshold_db, 1)
        mic_guard = dataclasses.replace(settings.mic_guard, threshold_db=threshold)
        self.hub.change_settings(dataclasses.replace(settings, mic_guard=mic_guard))
        return {
            "ok": True,
            "text": (
                f"Done. Quiet room {result.quiet_db:.0f} dB, your voice {result.talk_db:.0f} dB, "
                f"warning from {threshold:.0f} dB."
            ),
        }

    async def _json_body(self, request: web.Request) -> dict[str, Any]:
        origin = request.headers.get("Origin", "")
        if origin.removeprefix("http://") not in self.allowed_hosts:
            raise web.HTTPForbidden(text="Wrong origin.")
        try:
            body = await request.json()
        except ValueError as error:
            raise web.HTTPBadRequest(text="Not JSON.") from error
        if not isinstance(body, dict):
            raise web.HTTPBadRequest(text="Not an object.")
        self._check_laptop(request, body.get("t"))
        return body

    @property
    def setup_url(self) -> str:
        return f"http://127.0.0.1:{self.port}/setup?t={self.token}"


def qr_svg(text: str) -> str:
    code = qrcode.QRCode(error_correction=qrcode.constants.ERROR_CORRECT_M, border=4)
    code.add_data(text)
    code.make(fit=True)
    return code.make_image(image_factory=qrcode.image.svg.SvgPathImage).to_string(
        encoding="unicode"
    )


def qr_text(text: str) -> str:
    code = qrcode.QRCode(error_correction=qrcode.constants.ERROR_CORRECT_M, border=2)
    code.add_data(text)
    code.make(fit=True)
    out = io.StringIO()
    code.print_ascii(out=out, invert=True)
    return out.getvalue()
