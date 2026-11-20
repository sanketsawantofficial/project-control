"""The laptop app: find OBS, serve the phone, and keep going when OBS comes and goes.

    python -m project_control              # with OBS open
    python -m project_control --fake-obs   # try it without OBS

If this app stops, OBS and the stream carry on: we only ever send OBS commands.
"""

import argparse
import asyncio
import logging
import os
import secrets
import sys
from pathlib import Path
from typing import Any

from project_control import APP_NAME, DATA_FOLDER, __version__
from project_control.actions import Laptop
from project_control.buildinfo import build_label
from project_control.deckgen import deck_from_obs
from project_control.hub import Hub
from project_control.laptop import make_laptop
from project_control.net import lan_addresses
from project_control.obs.client import (
    Events,
    ObsAuthError,
    ObsClient,
    ObsClosed,
    ObsError,
    ObsNotReachable,
)
from project_control.obs.fake import FakeObs
from project_control.obs.find import find_obs_settings
from project_control.pairing import PairedPhones, write_whole_file
from project_control.server import Server, qr_text
from project_control.settings import Settings, SettingsTooNew, load, save
from project_control.window import open_window

log = logging.getLogger(__name__)

RETRY_SECONDS = 3.0
EVENTS = (
    Events.GENERAL
    | Events.SCENES
    | Events.INPUTS
    | Events.OUTPUTS
    | Events.SCENE_ITEMS
    | Events.INPUT_VOLUME_METERS
)


class ObsProblem(Exception):
    """Why we can't reach OBS right now, in words for the streamer."""


def data_folder() -> Path:
    if sys.platform == "win32":
        base = Path(os.environ.get("APPDATA") or Path.home() / "AppData" / "Roaming")
    else:
        base = Path(os.environ.get("XDG_CONFIG_HOME") or Path.home() / ".config")
    return base / DATA_FOLDER


def laptop_token(folder: Path) -> str:
    """The key to Setup and the OBS dock, kept so the dock's address survives restarts."""
    path = folder / "laptop-key.txt"
    try:
        token = path.read_text(encoding="utf-8").strip()
    except FileNotFoundError:
        token = ""
    if len(token) < 20:
        token = secrets.token_urlsafe(24)
        write_whole_file(path, token + "\n")
    return token


async def connect_obs(args: argparse.Namespace, fake: FakeObs | None) -> ObsClient:
    """One try at connecting. Reads OBS's settings each time, so a new password is picked up."""
    if fake is not None:
        client = ObsClient(fake.host, fake.port, events=EVENTS)
        await client.connect()
        return client
    settings = find_obs_settings(extra_files=[args.obs_settings] if args.obs_settings else [])
    if settings is not None and not settings.enabled and not args.obs_port:
        raise ObsProblem(
            "Remote control is off in OBS. In OBS: Tools › WebSocket Server Settings › "
            "tick Enable WebSocket server."
        )
    port = args.obs_port or (settings.port if settings else 4455)
    password = args.obs_password or (settings.password if settings else "")
    client = ObsClient("127.0.0.1", port, password, events=EVENTS)
    try:
        await client.connect()
    except ObsNotReachable as error:
        raise ObsProblem("OBS is closed. Open OBS and the deck comes back by itself.") from error
    except ObsAuthError as error:
        raise ObsProblem(
            "OBS refused the password. Close and reopen OBS; if it still fails, "
            "start this app with --obs-password."
        ) from error
    return client


async def follow_obs(
    hub: Hub, args: argparse.Namespace, settings_path: Path, first_run: bool
) -> None:
    """Connect, and reconnect whenever OBS closes, forever."""
    fake = None
    if args.fake_obs:
        fake = FakeObs()
        await fake.start()
        print("Using the built-in stand-in for OBS. Nothing here touches your real OBS.")
    said = ""
    while True:
        try:
            client = await connect_obs(args, fake)
        except ObsProblem as problem:
            if str(problem) != said:
                said = str(problem)
                print(said)
                hub.detach(said)
            await asyncio.sleep(RETRY_SECONDS)
            continue
        said = ""
        try:
            if first_run:
                settings = await deck_from_obs(client)
                save(settings_path, settings)
                hub.use_settings(settings)
                first_run = False
                print("Built your first deck from your OBS scenes.")
            await hub.attach(client)
            print(f"Connected to OBS {client.obs_version}.")
            reason = await client.wait_closed()
        except ObsError as error:
            reason = error
        finally:
            await client.close()
        message = (
            "OBS closed. The deck comes back when OBS opens."
            if isinstance(reason, ObsClosed)
            else f"Lost OBS: {reason}"
        )
        print(message)
        hub.detach(message)
        await asyncio.sleep(RETRY_SECONDS)


async def main(argv: list[str] | None = None, laptop: Laptop | None = None) -> None:
    args = parse_args(argv)
    folder = args.data or data_folder()
    if args.fake_obs and not args.data:
        folder = folder / "stand-in"  # never mix the stand-in's scenes into the real deck
    settings_path = folder / "settings.json"
    lock = claim_instance(folder)
    if lock is None:
        # Already running: a second click on the icon just opens Setup.
        try:
            url = (folder / "window-url.txt").read_text(encoding="utf-8").strip()
        except FileNotFoundError:
            url = ""
        print(f"{APP_NAME} is already running.")
        if url and not args.no_browser:
            open_window(url, folder / "window")
        return
    try:
        loaded = load(settings_path)
    except SettingsTooNew:
        print(
            f"Your settings were saved by a newer {APP_NAME}. Install the newer version, "
            f"or move {settings_path} away to start fresh."
        )
        return
    if loaded.problem:
        print(loaded.problem)
    first_run = not settings_path.exists()
    settings = loaded.settings if not first_run else Settings()

    hub = Hub(settings, laptop or make_laptop(), save=lambda new: save(settings_path, new))
    phones = PairedPhones(folder / "phones.json")
    server = Server(hub, phones, token=laptop_token(folder))
    addresses = [args.host] if args.host else lan_addresses()
    runner = await server.serve(addresses, args.port)
    write_whole_file(folder / "window-url.txt", server.app_url + "\n")
    server.window_profile = folder / "window"
    print(f"{APP_NAME} {__version__} ({build_label()}) is running.")
    if not addresses:
        print("No home network found: only this laptop can open the deck.")
    print(f"App window (this laptop only): {server.app_url}")
    if not phones.all():
        print("No phone paired yet. Open Setup and press Show QR code.")
    if args.qr:
        print(qr_text(server.phone_address))
    if not args.no_browser:
        open_window(server.app_url, server.window_profile)

    shortcuts = None
    if sys.platform == "win32" and not args.no_shortcuts:
        from project_control.icon import write_ico
        from project_control.win.tray import start_tray

        icon = folder / "icon.ico"
        if not icon.exists():
            write_ico(icon)
        shortcuts = start_tray(hub, server, asyncio.get_running_loop(), str(icon))
    try:
        await follow_obs(hub, args, settings_path, first_run)
    finally:
        if shortcuts is not None:
            shortcuts.stop()
        await runner.cleanup()


def parse_args(argv: list[str] | None) -> argparse.Namespace:
    parser = argparse.ArgumentParser(prog="python -m project_control", description=APP_NAME)
    parser.add_argument("--fake-obs", action="store_true", help="use a stand-in OBS")
    parser.add_argument("--data", type=Path, help="folder for settings and paired phones")
    parser.add_argument("--port", type=int, default=8765, help="first port to try")
    parser.add_argument("--host", help="this laptop's Wi-Fi address, if the guess is wrong")
    parser.add_argument("--obs-port", type=int, help="OBS WebSocket port, if not found")
    parser.add_argument("--obs-password", help="OBS WebSocket password, if not found")
    parser.add_argument("--obs-settings", type=Path, help="OBS's obs-websocket config.json")
    parser.add_argument("--no-browser", action="store_true", help="don't open Setup")
    parser.add_argument("--no-shortcuts", action="store_true", help="no tray or Panic shortcut")
    parser.add_argument("--qr", action="store_true", help="print the phone address as a QR code")
    return parser.parse_args(argv)


def claim_instance(folder: Path) -> Any:
    """Hold a lock while running, so a second start can tell. None if another holds it."""
    folder.mkdir(parents=True, exist_ok=True)
    handle = open(folder / "running.lock", "a+")  # noqa: SIM115 - held until the app ends
    try:
        if sys.platform == "win32":
            import msvcrt

            handle.seek(0)
            msvcrt.locking(handle.fileno(), msvcrt.LK_NBLCK, 1)
        else:
            import fcntl

            fcntl.flock(handle, fcntl.LOCK_EX | fcntl.LOCK_NB)
    except OSError:
        handle.close()
        return None
    return handle


def log_to_file_if_windowless() -> None:
    """Started from the Start menu there is no window (pythonw), so messages go to a log
    file the owner can send. Kept small: a new run starts a fresh file past 1 MB."""
    if sys.stdout is not None:
        return
    folder = data_folder()
    folder.mkdir(parents=True, exist_ok=True)
    path = folder / "app.log"
    mode = "w" if path.exists() and path.stat().st_size > 1_000_000 else "a"
    log = open(path, mode, encoding="utf-8", errors="replace", buffering=1)  # noqa: SIM115
    sys.stdout = sys.stderr = log


def run() -> None:
    log_to_file_if_windowless()
    if hasattr(sys.stdout, "reconfigure"):
        sys.stdout.reconfigure(errors="replace")
    logging.basicConfig(level=logging.WARNING, format="%(levelname)s %(name)s: %(message)s")
    try:
        asyncio.run(main())
    except (KeyboardInterrupt, asyncio.CancelledError):
        pass
    print("Stopped. OBS and your stream are unaffected.")
