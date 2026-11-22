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
import hmac
import logging
import secrets
import time
from collections.abc import Callable
from pathlib import Path
from typing import Any

from aiohttp import web

from project_control.constants import (
    MIC_CHECK_SECONDS,
    PHONE_FILES,
    PHONE_PAGES,
    PHONE_PORT,
    PORT_TRIES,
)
from project_control.core.hub import Hub
from project_control.link.pairing import PairedPhones
from project_control.system.net import is_this_computer, lan_addresses
from project_control.web.app_window import AppWindowRoutes
from project_control.web.dock import DockRoutes
from project_control.web.phone_link import PhoneLinkRoutes, Waiting
from project_control.web.qr import qr_svg, qr_text
from project_control.web.setup_page import SetupPageRoutes

log = logging.getLogger(__name__)

UNEXPECTED = (
    "Something went wrong on the laptop. Try again; if it keeps happening, "
    "Check connection › Copy details helps find out why."
)

__all__ = ["PHONE_FILES", "PHONE_PAGES", "Server", "Waiting", "qr_svg", "qr_text"]


class Server(PhoneLinkRoutes, AppWindowRoutes, DockRoutes, SetupPageRoutes):
    """The laptop's web server. Each group of pages lives in its own file (see the
    imports above); this class holds what they share and starts listening."""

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
        self.last_seen: dict[str, float] = {}  # phone id -> when it last left (this run)
        self.port = 0
        self._runner: web.AppRunner | None = None
        self._hosts: list[str] = []
        self.window_profile: Path | None = None  # the app window's own small profile
        self.window_icon = ""  # the .ico the window and the tray show
        self.data_folder: Path | None = None  # set by app.py: where "Start over" keeps a copy
        self.quit_app: Callable[[], None] | None = None  # set by app.py: stops the whole app
        self._icon: bytes | None = None
        self.mic_seconds = MIC_CHECK_SECONDS
        self._quiet: list[float] = []
        self.app = self._build()

    def _build(self) -> web.Application:
        @web.middleware
        async def guard(request: web.Request, handler: Any) -> web.StreamResponse:
            if request.host not in self.allowed_hosts:
                raise web.HTTPForbidden(text="Wrong address.")
            try:
                response = await handler(request)
            except web.HTTPException:
                raise
            except Exception:  # a bug must never leave the window with no answer
                log.exception("Unexpected error in %s", request.path)
                if request.method != "POST":
                    raise
                response = web.json_response({"ok": False, "text": UNEXPECTED}, status=500)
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
        app.router.add_get("/manifest.webmanifest", self._phone_manifest)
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
        app.router.add_post("/api/sound", self._api_sound)  # a sound file, from this laptop
        return app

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

    async def serve(self, addresses: list[str], first_port: int = PHONE_PORT) -> web.AppRunner:
        """Listen on this computer and its home-network addresses only, never everywhere."""
        hosts = list(dict.fromkeys(["127.0.0.1", *addresses]))
        last_error: OSError | None = None
        for port in range(first_port, first_port + PORT_TRIES):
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
            self._runner, self._hosts = runner, hosts
            return runner
        raise OSError(f"No free port for the phone page: {last_error}")

    async def follow_network(
        self, find: Callable[[], list[str]] = lan_addresses, every: float = 30.0
    ) -> None:
        """Notice a new Wi-Fi without a restart: listen on its address too, and give the phone
        that address (the QR code and Check connection follow)."""
        while True:
            await asyncio.sleep(every)
            await self.use_addresses(await asyncio.to_thread(find))

    async def use_addresses(self, addresses: list[str]) -> None:
        if self._runner is None:
            return
        for host in addresses:
            if host in self._hosts:
                continue
            try:
                await web.TCPSite(self._runner, host, self.port).start()
            except OSError as error:
                log.warning("Can't listen on %s: %s", host, error)
                continue
            self._hosts.append(host)
            self.allowed_hosts.add(f"{host}:{self.port}")
            log.info("Now also on the network at %s", host)
        if addresses and addresses[0] in self._hosts:
            self.phone_address = f"http://{addresses[0]}:{self.port}"
