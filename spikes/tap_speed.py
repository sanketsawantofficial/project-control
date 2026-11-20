"""Stage 1, test 2: how fast does a tap on the phone reach OBS?

Run it on the streaming laptop with OBS open:

    python -m spikes.tap_speed

A page with a QR code opens on the laptop. Scan it with the phone, then tap the big
keys 50 times, going back and forth between two scenes. The script times every tap.
"""

import argparse
import asyncio
import hmac
import io
import json
import secrets
import subprocess
import sys
import time
import webbrowser
from collections import deque
from collections.abc import Callable
from dataclasses import dataclass, field
from html import escape
from pathlib import Path
from typing import Any

import qrcode
import qrcode.image.svg
from aiohttp import WSMsgType, web

from project_control import APP_NAME, PROTOCOL_VERSION
from project_control.obs import Events, ObsClient, ObsError
from project_control.system.net import is_this_computer, lan_addresses
from spikes._common import (
    Ask,
    Effort,
    Results,
    Say,
    Stop,
    add_obs_options,
    ask,
    memory_mb,
    middle,
    open_obs,
    run_script,
    slow_end,
)

PHONE_FILES = Path(__file__).parent / "phone"
PHONE_PAGES = {
    "/": "index.html",
    "/app.css": "app.css",
    "/app.js": "app.js",
    "/awake.webm": "awake.webm",
    "/awake.mp4": "awake.mp4",
}
MAX_PRESSES_A_SECOND = 20
MAX_WRONG_CODES = 10
TARGET_MIDDLE_MS = 150
TARGET_SLOW_MS = 300
LABELS = {"1": "laptop idle", "2": "game and recording running"}
# Every "address:port" the server answers on. Requests under any other name are refused.
ALLOWED_HOSTS = web.AppKey("allowed_hosts", set)


@dataclass
class Tap:
    """One press of a key on the phone."""

    scene: str
    ok: bool
    obs_ms: float  # how long OBS took to say yes, measured on the laptop
    round_trip_ms: float | None = None  # finger down to the phone knowing, measured on the phone

    @property
    def tap_to_obs_ms(self) -> float | None:
        """Finger down to OBS confirming. The phone and laptop clocks can't be compared,
        so this takes half of the travel time (there and back) plus OBS's own part."""
        if self.round_trip_ms is None:
            return None
        return max(self.round_trip_ms - self.obs_ms, 0.0) / 2 + self.obs_ms


@dataclass(eq=False)
class Phone:
    """One connected phone."""

    socket: web.WebSocketResponse
    last_n: int | None = None
    recent: deque[float] = field(default_factory=deque)
    taps: dict[int, Tap] = field(default_factory=dict)

    async def send(self, message: dict[str, Any]) -> None:
        try:
            await self.socket.send_json({"v": PROTOCOL_VERSION, **message})
        except (ConnectionError, RuntimeError):
            pass  # the phone has gone; its socket loop will notice


class TapTest:
    """Everything the test knows: the phones, the taps so far and what OBS shows."""

    def __init__(
        self,
        obs: ObsClient,
        scenes: list[str],
        live: str | None,
        *,
        goal: int = 50,
        label: str = "",
    ):
        self.obs = obs
        self.scenes = scenes
        self.live = live
        self.goal = goal
        self.label = label
        self.token = secrets.token_urlsafe(16)
        self.code = f"{secrets.randbelow(10**6):06d}"
        self.wrong_codes = 0
        self.phones: set[Phone] = set()
        self.taps: list[Tap] = []
        self.missed = 0
        self.doubles = 0
        self.opened_ms: float | None = None
        self.user_agent = ""
        self.screen = ""
        self.awake_tried: list[str] = []
        self.finished = asyncio.Event()
        self._tasks: set[asyncio.Task[None]] = set()
        obs.on("CurrentProgramSceneChanged", self._scene_changed)

    # Who may connect

    def allows(self, hello: dict[str, Any]) -> bool:
        """A phone gets in with the token from the QR code, or with the typed code."""
        token = hello.get("token")
        if isinstance(token, str) and hmac.compare_digest(token, self.token):
            return True
        code = hello.get("code")
        if isinstance(code, str) and self.wrong_codes < MAX_WRONG_CODES:
            if hmac.compare_digest(code, self.code):
                return True
            self.wrong_codes += 1
        return False

    def refusal(self) -> str:
        if self.wrong_codes >= MAX_WRONG_CODES:
            return "Too many wrong codes. Start the test again on the laptop."
        return "That didn't match. Scan the code on the laptop again, or retype the 6 digits."

    # Messages

    def state(self) -> dict[str, Any]:
        return {
            "type": "state",
            "app": APP_NAME,
            "scenes": self.scenes,
            "scene": self.live,
            "count": self.accepted(),
            "goal": self.goal,
        }

    async def broadcast(self, message: dict[str, Any]) -> None:
        for phone in list(self.phones):
            await phone.send(message)

    async def handle(self, phone: Phone, message: dict[str, Any]) -> None:
        kind = message.get("type")
        if kind == "press":
            await self._press(phone, message)
        elif kind == "report":
            self._report(phone, message)
        elif kind == "opened":
            ms = message.get("ms")
            if isinstance(ms, int | float) and 0 <= ms < 600_000:
                self.opened_ms = float(ms)
        elif kind == "awake":
            way = str(message.get("way", "?"))[:1]
            note = str(message.get("note", "on" if message.get("on") else "off"))[:20]
            self.awake_tried.append(f"{way}: {note}")

    async def _press(self, phone: Phone, message: dict[str, Any]) -> None:
        n = message.get("n")
        key = message.get("key")
        if not isinstance(n, int) or isinstance(n, bool) or not isinstance(key, str):
            return
        if not key.startswith("scene:"):
            return

        def ack(ok: bool, toast: str, obs_ms: float = 0.0) -> dict[str, Any]:
            return {
                "type": "ack",
                "n": n,
                "ok": ok,
                "toast": toast,
                "obsMs": round(obs_ms, 1),
                "count": self.accepted(),
                "goal": self.goal,
            }

        now = time.monotonic()
        while phone.recent and now - phone.recent[0] > 1.0:
            phone.recent.popleft()
        if len(phone.recent) >= MAX_PRESSES_A_SECOND:
            await phone.send(ack(False, "Too fast. Slow down a little."))
            return
        phone.recent.append(now)

        if phone.last_n is not None:
            if n <= phone.last_n:
                self.doubles += 1  # the same press arrived twice
                return
            self.missed += n - phone.last_n - 1  # presses that never arrived
        phone.last_n = n

        if self.finished.is_set():
            await phone.send(ack(False, "The test is finished."))
            return
        name = key.removeprefix("scene:")
        if name not in self.scenes:
            await phone.send(ack(False, "That scene isn't in OBS."))
            return

        started = time.perf_counter()
        try:
            await self.obs.call("SetCurrentProgramScene", {"sceneName": name}, timeout=3)
            ok, toast = True, f"{name} is live"
        except TimeoutError:
            ok, toast = False, "OBS didn't answer."
        except ObsError:
            ok, toast = False, "OBS said no."
        obs_ms = (time.perf_counter() - started) * 1000
        tap = Tap(name, ok, obs_ms)
        phone.taps[n] = tap
        self.taps.append(tap)
        await phone.send(ack(ok, toast, obs_ms))

    def _report(self, phone: Phone, message: dict[str, Any]) -> None:
        n = message.get("n")
        ms = message.get("ms")
        if not isinstance(n, int) or isinstance(n, bool) or n not in phone.taps:
            return
        if not isinstance(ms, int | float) or isinstance(ms, bool) or not 0 <= ms < 60_000:
            return
        tap = phone.taps[n]
        tap.round_trip_ms = float(ms)
        if len(self.measured()) >= self.goal and not self.finished.is_set():
            self.finished.set()
            text = f"Done: {self.goal} taps measured. Look at the laptop."
            self._spawn(self.broadcast({"type": "done", "text": text}))

    def _scene_changed(self, data: dict[str, Any]) -> None:
        """OBS says the live scene changed, whoever changed it. Only now do phones show it."""
        self.live = data.get("sceneName")
        self._spawn(self.broadcast(self.state()))

    def _spawn(self, work: Any) -> None:
        task = asyncio.ensure_future(work)
        self._tasks.add(task)
        task.add_done_callback(self._tasks.discard)

    # Results

    def accepted(self) -> int:
        """Presses OBS said yes to."""
        return sum(tap.ok for tap in self.taps)

    def measured(self) -> list[Tap]:
        """Accepted presses whose full round trip the phone has reported."""
        return [tap for tap in self.taps if tap.ok and tap.round_trip_ms is not None]

    def results(self, effort: Effort) -> Results:
        results = Results("test 2: tap speed")
        results.add("Run", self.label or "not said")
        results.add("Phone's browser", self.user_agent or "no phone connected")
        results.add("Phone's screen", self.screen or "unknown")
        if self.opened_ms is not None:
            results.add("Seconds for the page to open", f"{self.opened_ms / 1000:.1f}")
        taps = self.measured()
        results.add("Taps measured", f"{len(taps)} of {self.goal}")
        if taps:
            to_obs = [tap.tap_to_obs_ms or 0.0 for tap in taps]
            shown = [tap.round_trip_ms or 0.0 for tap in taps]
            obs = [tap.obs_ms for tap in taps]
            results.add(
                "Tap to OBS (estimated)",
                f"middle {middle(to_obs):.0f} ms, 95 of 100 under {slow_end(to_obs):.0f} ms",
            )
            results.add(
                "Tap to the phone showing it (measured)",
                f"middle {middle(shown):.0f} ms, 95 of 100 under {slow_end(shown):.0f} ms, "
                f"slowest {max(shown):.0f} ms",
            )
            results.add("OBS's own part", f"middle {middle(obs):.1f} ms")
            met = middle(to_obs) < TARGET_MIDDLE_MS and slow_end(to_obs) < TARGET_SLOW_MS
            results.add(
                f"Target (middle under {TARGET_MIDDLE_MS} ms, 95 of 100 under {TARGET_SLOW_MS} ms)",
                "met" if met else "NOT met",
            )
        results.add("Presses OBS refused or didn't answer", sum(not t.ok for t in self.taps))
        results.add("Missed taps", self.missed)
        results.add("Double taps", self.doubles)
        results.add("Keep-screen-on ways tried", ", ".join(self.awake_tried) or "none")
        results.add("This script's CPU", f"{effort.cpu_percent():.1f}% of the whole CPU")
        memory = memory_mb()
        results.add("This script's memory", f"{memory:.0f} MB" if memory else "see Task Manager")
        return results


# The small web server


def qr_svg(text: str) -> str:
    """The QR code as a picture. Plain and small, so old cameras can read it."""
    code = qrcode.QRCode(error_correction=qrcode.constants.ERROR_CORRECT_M, border=4)
    code.add_data(text)
    code.make(fit=True)
    image = code.make_image(image_factory=qrcode.image.svg.SvgPathImage)
    return image.to_string(encoding="unicode")


def qr_text(text: str) -> str:
    """The QR code drawn with characters, for the terminal window."""
    code = qrcode.QRCode(error_correction=qrcode.constants.ERROR_CORRECT_M, border=2)
    code.add_data(text)
    code.make(fit=True)
    out = io.StringIO()
    code.print_ascii(out=out, invert=True)
    return out.getvalue()


def build_app(test: TapTest, url_for_phone: Callable[[], str]) -> web.Application:
    """The app that serves the phone page, the live link and the laptop's QR page.

    app[ALLOWED_HOSTS] must be filled with every "address:port" we answer on.
    """

    @web.middleware
    async def guard(request: web.Request, handler: Any) -> web.StreamResponse:
        # Answer only when asked by our own address. This stops other websites from
        # reaching the page through a made-up name.
        if request.host not in request.app[ALLOWED_HOSTS]:
            raise web.HTTPForbidden(text="This isn't the test page's address.")
        response = await handler(request)
        if not response.prepared:
            response.headers["Content-Security-Policy"] = (
                "default-src 'self'; "
                f"connect-src 'self' ws://{request.host}; "
                "media-src 'self' blob:; img-src 'self' data:"
            )
            response.headers["X-Content-Type-Options"] = "nosniff"
            response.headers["Referrer-Policy"] = "no-referrer"
            response.headers["Cache-Control"] = "no-store"
        return response

    async def phone_page(request: web.Request) -> web.StreamResponse:
        return web.FileResponse(PHONE_FILES / PHONE_PAGES[request.path])

    def laptop_only(request: web.Request) -> None:
        if not is_this_computer(request.remote):
            raise web.HTTPForbidden(text="This page is for the laptop only.")

    async def laptop_page(request: web.Request) -> web.StreamResponse:
        laptop_only(request)
        url = url_for_phone()
        address = url.split("//", 1)[1].split("/", 1)[0]
        html = f"""<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>{escape(APP_NAME)} tap test</title>
<link rel="stylesheet" href="/app.css">
</head>
<body class="laptop">
<h1>Scan this with the phone's camera</h1>
<p>The phone must be on the same Wi-Fi as this laptop.</p>
<div class="qr">{qr_svg(url)}</div>
<p>Camera can't read it? In the phone's browser, open <code>{escape(address)}</code>
and type the code <code>{escape(test.code)}</code></p>
<p id="count" class="count">Waiting for the phone…</p>
<ol>
<li>Tap a key on the phone, then another, back and forth.</li>
<li>Keep going until the phone says the test is finished.</li>
<li>The results appear in the terminal window.</li>
</ol>
<script src="/laptop.js"></script>
</body>
</html>"""
        return web.Response(text=html, content_type="text/html")

    async def laptop_script(request: web.Request) -> web.StreamResponse:
        laptop_only(request)
        return web.FileResponse(PHONE_FILES / "laptop.js")

    async def laptop_status(request: web.Request) -> web.StreamResponse:
        laptop_only(request)
        return web.json_response(
            {
                "phones": len(test.phones),
                "count": len(test.measured()),
                "goal": test.goal,
                "finished": test.finished.is_set(),
            }
        )

    async def live(request: web.Request) -> web.StreamResponse:
        origin = request.headers.get("Origin", "")
        if origin.removeprefix("http://") not in request.app[ALLOWED_HOSTS]:
            raise web.HTTPForbidden(text="Wrong origin.")
        socket = web.WebSocketResponse(heartbeat=20, max_msg_size=4096)
        await socket.prepare(request)
        phone = Phone(socket)
        try:
            hello = await socket.receive_json(timeout=10)
        except (TypeError, ValueError, TimeoutError):
            await socket.close()
            return socket
        if not isinstance(hello, dict) or hello.get("v") != PROTOCOL_VERSION:
            await phone.send({"type": "update", "text": "Reload this page to update it."})
            await socket.close()
            return socket
        if not test.allows(hello):
            await phone.send({"type": "refused", "text": test.refusal()})
            await socket.close()
            return socket

        test.user_agent = str(hello.get("ua", ""))[:300]
        test.screen = str(hello.get("screen", ""))[:20]
        test.phones.add(phone)
        welcome = test.state()
        if "code" in hello:
            welcome["token"] = test.token  # so a typed code needn't be typed again
        await phone.send(welcome)
        try:
            async for message in socket:
                if message.type is not WSMsgType.TEXT:
                    continue
                try:
                    payload = json.loads(message.data)
                except json.JSONDecodeError:
                    continue
                if isinstance(payload, dict) and payload.get("v") == PROTOCOL_VERSION:
                    await test.handle(phone, payload)
        finally:
            test.phones.discard(phone)
        return socket

    app = web.Application(middlewares=[guard])
    app[ALLOWED_HOSTS] = set()
    for path in PHONE_PAGES:
        app.router.add_get(path, phone_page)
    app.router.add_get("/live", live)
    app.router.add_get("/laptop", laptop_page)
    app.router.add_get("/laptop.js", laptop_script)
    app.router.add_get("/laptop/status", laptop_status)
    return app


async def serve(
    app: web.Application, addresses: list[str], first_port: int
) -> tuple[web.AppRunner, int]:
    """Listen on this computer and on its home-network addresses only, never everywhere."""
    hosts = list(dict.fromkeys(["127.0.0.1", *addresses]))
    last_error: OSError | None = None
    for port in range(first_port, first_port + 10):
        runner = web.AppRunner(app, access_log=None)
        await runner.setup()
        try:
            for host in hosts:
                await web.TCPSite(runner, host, port).start()
        except OSError as error:
            last_error = error
            await runner.cleanup()
            continue
        app[ALLOWED_HOSTS].update(f"{host}:{port}" for host in [*hosts, "localhost"])
        return runner, port
    raise Stop(f"I couldn't open a port for the phone page: {last_error}")


def windows_network_type() -> str | None:
    """Whether Windows treats this network as Private or Public. Phones are often blocked
    on a Public one."""
    if sys.platform != "win32":
        return None
    command = (
        "(Get-NetConnectionProfile | ForEach-Object { $_.Name + ': ' + $_.NetworkCategory })"
        " -join '; '"
    )
    try:
        done = subprocess.run(
            ["powershell", "-NoProfile", "-Command", command],
            capture_output=True,
            text=True,
            timeout=15,
            check=False,
        )
    except (OSError, subprocess.SubprocessError):
        return None
    return done.stdout.strip() or None


def parse_arguments(argv: list[str] | None = None) -> argparse.Namespace:
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("--taps", type=int, default=50, help="how many taps to measure (50)")
    parser.add_argument("--label", help='what this run is, for example "laptop idle"')
    parser.add_argument("--host", help="this laptop's address on the Wi-Fi, if the guess is wrong")
    parser.add_argument("--port", type=int, default=8765, help="port for the phone page (8765)")
    parser.add_argument("--no-browser", action="store_true", help="don't open the QR page")
    add_obs_options(parser)
    return parser.parse_args(argv)


async def run(
    args: argparse.Namespace,
    ask_: Ask = ask,
    say: Say = print,
    open_browser: Callable[[str], object] = webbrowser.open,
    ready: Callable[[TapTest, str, int], object] | None = None,
) -> Results:
    say(f"{APP_NAME}, stage 1, test 2: tap speed")
    say("")
    link = await open_obs(args, Events.SCENES, say)
    runner: web.AppRunner | None = None
    try:
        scenes, live = await link.client.scene_list()
        if len(scenes) < 2:
            raise Stop("OBS has only one scene. Add a second scene in OBS, then run this again.")
        label = args.label
        if not label:
            say("Which run is this?")
            say("  1 = the laptop is idle (only OBS is open)")
            say("  2 = a game and a recording are running")
            label = LABELS.get((await ask_("Type 1 or 2 and press Enter: ")).strip(), "not said")
        addresses = [args.host] if args.host else lan_addresses()
        if not addresses:
            raise Stop(
                "This laptop isn't on a home network that I can see.\n"
                "Connect it to the same Wi-Fi as the phone and run this again.\n"
                "If it is connected, find its address (Settings > Network > Properties, "
                '"IPv4 address")\nand run this again with  --host <that address>'
            )

        test = TapTest(link.client, scenes, live, goal=args.taps, label=label)
        url = ""
        app = build_app(test, lambda: url)
        runner, port = await serve(app, addresses, args.port)
        address = f"{addresses[0]}:{port}"
        url = f"http://{address}/#t={test.token}"
        effort = Effort()

        say("")
        say("If Windows asks whether to allow this through the firewall, click Allow,")
        say("and write down that it asked.")
        say("")
        say("A page with a QR code is opening in your browser. Scan it with the phone.")
        say(f"Camera can't read it? On the phone, open  {address}  and type  {test.code}")
        say(f"Or send this link to the phone: {url}")
        say("")
        say(qr_text(url))
        if not args.no_browser:
            open_browser(f"http://127.0.0.1:{port}/laptop")
        network = await asyncio.to_thread(windows_network_type)
        if network:
            say(f"Windows network type: {network}")
            if "Public" in network:
                say("  A Public network usually blocks the phone. If the phone can't connect,")
                say("  set this Wi-Fi to Private in Windows Settings > Network.")
        say(f"Waiting for {test.goal} taps. Press Ctrl+C to stop early.")
        if ready is not None:
            ready(test, url, port)

        finished = asyncio.ensure_future(test.finished.wait())
        obs_gone = asyncio.ensure_future(link.client.wait_closed())
        try:
            await asyncio.wait({finished, obs_gone}, return_when=asyncio.FIRST_COMPLETED)
            if not test.finished.is_set():
                say("OBS closed, so the test stops here.")
            await asyncio.sleep(0.5)  # let "done" reach the phone
        except asyncio.CancelledError:
            say("Stopped early. Here is what was measured so far.")
        finally:
            finished.cancel()
            obs_gone.cancel()

        results = test.results(effort)
        if network:
            results.add("Windows network type", network)
    finally:
        if runner is not None:
            await runner.cleanup()
        await link.close()
    results.show(say, save=not args.fake_obs)
    return results


def main() -> None:
    run_script(lambda: run(parse_arguments()))


if __name__ == "__main__":
    main()
