"""The laptop app: find OBS, serve the phone, and keep going when OBS comes and goes.

    python -m project_control              # with OBS open
    python -m project_control --fake-obs   # try it without OBS

If this app stops, OBS and the stream carry on: we only ever send OBS commands.
"""

import argparse
import asyncio
import logging
import os
import re
import secrets
import sys
from dataclasses import replace
from pathlib import Path
from typing import Any

from project_control import APP_NAME, DATA_FOLDER, __version__
from project_control.config import Config, load_config
from project_control.constants import OBS_PASSWORD_FILE, OBS_PORT, OBS_RETRY_SECONDS
from project_control.core import templates
from project_control.core.actions import Laptop
from project_control.core.backups import Backups
from project_control.core.buildinfo import build_label
from project_control.core.deckgen import deck_from_obs
from project_control.core.hub import Hub
from project_control.core.settings import Settings, SettingsTooNew, load, save
from project_control.core.sounds import SoundLibrary
from project_control.core.usage import Usage
from project_control.link.pairing import PairedPhones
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
from project_control.system.laptop import make_laptop
from project_control.system.net import lan_addresses
from project_control.system.window import open_window
from project_control.utils.files import write_whole_file
from project_control.web.server import Server, qr_text

log = logging.getLogger(__name__)

EVENTS = (
    Events.GENERAL
    | Events.SCENES
    | Events.INPUTS
    | Events.OUTPUTS
    | Events.MEDIA_INPUTS  # a sound finished, so its file is cleared from OBS
    | Events.SCENE_ITEMS
    | Events.VENDORS  # plugins' own reports, such as the vertical canvas's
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
    except (OSError, UnicodeDecodeError):  # missing or damaged: a new key, nothing breaks
        token = ""
    if len(token) < 20 or not re.fullmatch(r"[A-Za-z0-9_-]+", token):
        token = secrets.token_urlsafe(24)
        write_whole_file(path, token + "\n")
    return token


def read_obs_password(folder: Path) -> str:
    """The OBS password typed on Check connection, kept on this laptop only (OBS keeps the
    same password in its own settings file, readable the same way)."""
    try:
        text = (folder / OBS_PASSWORD_FILE).read_text(encoding="utf-8").strip()
    except (OSError, UnicodeDecodeError):
        return ""
    return text if len(text) <= 200 and text.isprintable() else ""


async def connect_obs(
    args: argparse.Namespace,
    fake: FakeObs | None,
    details: dict[str, Any] | None = None,
    typed_password: str = "",
) -> ObsClient:
    """One try at connecting. Reads OBS's settings each time, so a new password is picked up.
    What it finds goes into `details` for the app's "Check connection" page."""
    details = {} if details is None else details
    details.clear()
    if fake is not None:
        details.update(practice=True)
        client = ObsClient(fake.host, fake.port, events=EVENTS)
        await client.connect()
        details.update(connected=True, obs_version=client.obs_version)
        return client
    settings = find_obs_settings(extra_files=[args.obs_settings] if args.obs_settings else [])
    details.update(
        settings_file=str(settings.source) if settings else "",
        enabled=settings.enabled if settings else None,
        password_found=bool(settings and settings.password) or bool(typed_password),
        auth_required=settings.auth_required if settings else None,
        port=args.obs_port or (settings.port if settings else OBS_PORT),
    )
    if settings is not None and not settings.enabled and not args.obs_port:
        details.update(problem="off")
        raise ObsProblem(
            "Remote control is off in OBS. In OBS: Tools › WebSocket Server Settings › "
            "tick Enable WebSocket server."
        )
    port = args.obs_port or (settings.port if settings else OBS_PORT)
    # The password from the command line, then OBS's own settings, then the one typed on
    # Check connection: each is tried in turn, so a stale one never locks OBS out.
    found = settings.password if settings else ""
    passwords = list(dict.fromkeys([args.obs_password or "", found, typed_password]))
    passwords = [p for p in passwords if p] or [""]
    for number, password in enumerate(passwords, 1):
        client = ObsClient("127.0.0.1", port, password, events=EVENTS)
        try:
            await client.connect()
        except ObsNotReachable as error:
            details.update(problem="closed")
            raise ObsProblem(
                "OBS is closed. Open OBS and the deck comes back by itself."
            ) from error
        except ObsAuthError as error:
            if number < len(passwords):
                continue
            details.update(problem="password")
            raise ObsProblem(
                "OBS refused the password. Type OBS's password on the Check connection page."
            ) from error
        details.update(connected=True, obs_version=client.obs_version)
        return client
    raise ObsProblem("OBS refused the password.")  # never reached: the loop always returns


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
        if not hub.settings.use_obs:  # a deck for work only: OBS is never looked for
            if hub.live is not None or said != "off":
                said = "off"
                hub.detach("")
            await asyncio.sleep(1)
            continue
        if said == "off":
            said = ""
        try:
            client = await connect_obs(args, fake, hub.obs_details, hub.obs_password)
        except ObsProblem as problem:
            if str(problem) != said:
                said = str(problem)
                print(said)
                hub.detach(said)
            await asyncio.sleep(OBS_RETRY_SECONDS)
            continue
        said = ""
        try:
            await fill_from_obs(hub, client, first_run)
            first_run = False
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
        await asyncio.sleep(OBS_RETRY_SECONDS)


async def fill_from_obs(hub: Hub, client: ObsClient, first_run: bool) -> bool:
    """Decks waiting for OBS get the person's own scenes: a new install's empty deck, and a
    Streaming deck picked while OBS was closed and not changed since. True if it did."""
    current = hub.settings
    streaming = templates.by_id("streaming")
    # A new install waits for "What will you use it for?": nothing is built for streaming
    # unless the person picks it (hub.add_templates builds it from OBS then). Practice with
    # the stand-in OBS is about streaming, so it gets its deck at once.
    ready = current.welcomed or hub.practice
    blank = first_run and ready and all(not page.keys for page in current.all_pages())
    waiting = [
        index
        for index, profile in enumerate(current.profiles)
        if streaming is not None
        and profile.pages == streaming.pages
        and profile.bar == streaming.bar
    ]
    if not blank and not waiting:
        return False
    built = await deck_from_obs(client)
    bar = built.profile.bar
    if blank:
        profiles = list(current.profiles)
        profiles[current.active] = replace(current.profile, pages=built.pages, bar=bar)
        hub.change_settings(replace(current, profiles=tuple(profiles), panic=built.panic))
    else:
        profiles = tuple(
            replace(profile, pages=built.pages, bar=bar) if index in waiting else profile
            for index, profile in enumerate(current.profiles)
        )
        hub.change_settings(replace(current, profiles=profiles, panic=current.panic or built.panic))
    print("Built your streaming deck from your OBS scenes.")
    return True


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
            icon = folder / "icon.ico"
            open_window(url, folder / "window", str(icon) if icon.exists() else "")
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

    backups = Backups(folder / "backups", settings_path)
    backups.before_save()  # a copy as the app starts, unless one is recent

    def save_with_backup(new: Settings) -> None:
        backups.before_save()  # the deck as it was, at most every half hour
        save(settings_path, new)

    hub = Hub(settings, laptop or make_laptop(), save=save_with_backup)
    hub.backups = backups
    hub.updates.turn(settings.check_updates)  # off unless the person turned it on
    hub.practice = bool(args.fake_obs)
    hub.obs_password = read_obs_password(folder)
    hub.usage = Usage(folder / "usage.json")  # key counts, on this laptop only
    hub.use_sound_library(SoundLibrary(folder / "sounds"))  # the person's own sounds
    phones = PairedPhones(folder / "phones.json")
    server = Server(hub, phones, token=laptop_token(folder))
    addresses = [args.host] if args.host else lan_addresses()
    runner = await server.serve(addresses, args.port)
    write_whole_file(folder / "window-url.txt", server.app_url + "\n")
    server.window_profile = folder / "window"
    server.data_folder = folder
    if sys.platform == "win32":
        from project_control.system.icon import write_ico

        icon = folder / "icon.ico"
        if not icon.exists():
            write_ico(icon)
        server.window_icon = str(icon)
    main_task = asyncio.current_task()
    server.quit_app = main_task.cancel if main_task else None
    print(f"{APP_NAME} {__version__} ({build_label()}) is running.")
    if not addresses:
        print("No home network found: only this laptop can open the deck.")
    print(f"App window (this laptop only): {server.app_url}")
    if not phones.all():
        print("No phone paired yet. Open Setup and press Show QR code.")
    if args.qr:
        print(qr_text(server.phone_address))
    if not args.no_browser:
        open_window(server.app_url, server.window_profile, server.window_icon)

    shortcuts = None
    if sys.platform == "win32" and not args.no_shortcuts:
        from project_control.system.win.tray import start_tray

        shortcuts = start_tray(hub, server, asyncio.get_running_loop(), server.window_icon)
    front = asyncio.create_task(hub.watch_front_app())  # decks that switch by themselves
    network = None if args.host else asyncio.create_task(server.follow_network())
    settings_now = hub.settings
    await hub.chat.use(  # live chat
        settings_now.chat_twitch, settings_now.chat_youtube, settings_now.chat_kick
    )
    try:
        await follow_obs(hub, args, settings_path, first_run)
    finally:
        front.cancel()
        if network is not None:
            network.cancel()
        await hub.chat.stop()
        hub.usage.save()
        if shortcuts is not None:
            shortcuts.stop()
        await runner.cleanup()


def parse_args(argv: list[str] | None, config: Config | None = None) -> argparse.Namespace:
    """Command-line options. Their defaults come from the environment (config.py)."""
    config = config or load_config()
    parser = argparse.ArgumentParser(prog="python -m project_control", description=APP_NAME)
    parser.add_argument("--fake-obs", action="store_true", help="use a stand-in OBS")
    parser.add_argument(
        "--data", type=Path, default=config.data_dir, help="folder for settings and phones"
    )
    parser.add_argument("--port", type=int, default=config.port, help="first port to try")
    parser.add_argument("--host", help="this laptop's Wi-Fi address, if the guess is wrong")
    parser.add_argument(
        "--obs-port", type=int, default=config.obs_port, help="OBS port, if not found"
    )
    parser.add_argument(
        "--obs-password", default=config.obs_password or None, help="OBS password, if not found"
    )
    parser.add_argument("--obs-settings", type=Path, help="OBS's obs-websocket config.json")
    parser.add_argument(
        "--no-browser",
        action="store_true",
        default=not config.open_window,
        help="don't open the app window",
    )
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
    try:
        config = load_config()
    except ValueError as error:
        print(f"Setting problem: {error}")
        return
    logging.basicConfig(level=config.log_level, format="%(levelname)s %(name)s: %(message)s")
    try:
        asyncio.run(main())
    except (KeyboardInterrupt, asyncio.CancelledError):
        pass
    print("Stopped. OBS and your stream are unaffected.")
