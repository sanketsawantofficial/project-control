"""Shared by the three stage 1 test scripts: reaching OBS, measuring, and printing results."""

import argparse
import asyncio
import math
import os
import statistics
import sys
import time
from collections.abc import Awaitable, Callable
from dataclasses import dataclass
from pathlib import Path

from project_control import APP_NAME
from project_control.obs import (
    Events,
    ObsAuthError,
    ObsClient,
    ObsNotReachable,
    find_obs_settings,
)
from project_control.obs.fake import FakeObs
from project_control.obs.find import obs_folders

OUT_FOLDER = Path(__file__).parent / "out"

Say = Callable[[str], None]
Ask = Callable[[str], Awaitable[str]]


class Stop(Exception):
    """End the script with a plain message for the person running it."""


def add_obs_options(parser: argparse.ArgumentParser) -> None:
    group = parser.add_argument_group("reaching OBS (normally you need none of these)")
    group.add_argument(
        "--fake-obs",
        action="store_true",
        help="practise without OBS: use a built-in stand-in instead",
    )
    group.add_argument(
        "--obs-settings",
        type=Path,
        metavar="FILE",
        help="OBS's WebSocket settings file (config.json), for a portable OBS",
    )
    group.add_argument("--obs-port", type=int, metavar="PORT", help="OBS's WebSocket port")
    group.add_argument(
        "--obs-password",
        metavar="PASSWORD",
        help="OBS's WebSocket password, if it can't be read from OBS's settings",
    )


@dataclass
class ObsLink:
    """An open connection to OBS, and how we got it."""

    client: ObsClient
    settings_file: str
    password_read: bool
    fake: FakeObs | None = None

    async def close(self) -> None:
        await self.client.close()
        if self.fake is not None:
            await self.fake.stop()


async def open_obs(args: argparse.Namespace, events: Events, say: Say = print) -> ObsLink:
    """Find OBS's settings, connect, and explain plainly when something is in the way."""
    if args.fake_obs:
        fake = FakeObs()
        await fake.start()
        client = ObsClient(fake.host, fake.port, events=events)
        await client.connect()
        say("Using the built-in stand-in for OBS. Nothing here touches your real OBS.")
        return ObsLink(client, "(stand-in OBS)", False, fake)

    extra = [args.obs_settings] if args.obs_settings else []
    if args.obs_settings and not args.obs_settings.is_file():
        raise Stop(f"There is no file at {args.obs_settings}.")
    settings = find_obs_settings(extra_files=extra)
    if settings is None and not (args.obs_port or args.obs_password):
        looked = "\n".join(f"  {folder}" for folder in obs_folders()[:3])
        raise Stop(
            "I couldn't find OBS's settings on this computer. I looked in:\n"
            f"{looked}\n"
            "Open OBS once, then run this again. If you use a portable OBS, add\n"
            "  --obs-settings <path to plugin_config\\obs-websocket\\config.json>"
        )
    if settings is not None and not settings.enabled and not args.obs_port:
        raise Stop(
            "Remote control is switched off in OBS. To switch it on:\n"
            "  1. In OBS, open the Tools menu and choose WebSocket Server Settings.\n"
            '  2. Tick "Enable WebSocket server" and click OK.\n'
            "  3. Run this again."
        )

    port = args.obs_port or (settings.port if settings else 4455)
    password = args.obs_password or (settings.password if settings else "")
    password_read = bool(settings and settings.password and not args.obs_password)
    if settings is not None:
        say(f"Found OBS's settings in {settings.source}")
        if password_read:
            say("Read the password from there (it stays on this computer and is never shown).")

    client = ObsClient("127.0.0.1", port, password, events=events)
    try:
        await client.connect()
    except ObsNotReachable as error:
        raise Stop(
            f"OBS isn't answering on port {port}. Is OBS open?\n"
            "If it is, check Tools > WebSocket Server Settings: the server must be enabled."
        ) from error
    except ObsAuthError as error:
        raise Stop(
            "OBS refused the password. Close OBS, open it again and run this once more.\n"
            "If it still fails, open Tools > WebSocket Server Settings > Show Connect Info\n"
            "and run this again with  --obs-password <the password shown there>"
        ) from error
    return ObsLink(client, str(settings.source) if settings else "(typed by hand)", password_read)


async def ask(prompt: str) -> str:
    """Ask a question in the terminal without freezing the connection to OBS."""
    try:
        return await asyncio.to_thread(input, prompt)
    except EOFError:
        return ""


async def yes_or_no(question: str, ask_: Ask = ask) -> str:
    answer = (await ask_(f"{question} (y/n): ")).strip().lower()
    if answer.startswith("y"):
        return "yes"
    if answer.startswith("n"):
        return "no"
    return "not answered"


def middle(values: list[float]) -> float:
    """The tap in the middle: half were faster, half slower."""
    return statistics.median(values)


def slow_end(values: list[float]) -> float:
    """95 of 100 were at or under this. For 50 values it is the 3rd slowest."""
    ordered = sorted(values)
    return ordered[max(0, math.ceil(0.95 * len(ordered)) - 1)]


class Effort:
    """How much of the computer this script has used since it was made."""

    def __init__(self) -> None:
        self._wall = time.perf_counter()
        self._cpu = time.process_time()

    def cpu_percent(self) -> float:
        """Share of the whole CPU, the number Task Manager shows."""
        wall = max(time.perf_counter() - self._wall, 1e-9)
        return (time.process_time() - self._cpu) / wall / (os.cpu_count() or 1) * 100


def memory_mb() -> float | None:
    """Memory this script is using, or None when the system won't say."""
    try:
        if sys.platform == "win32":
            import ctypes
            from ctypes import wintypes

            class Counters(ctypes.Structure):
                _fields_ = [
                    ("cb", wintypes.DWORD),
                    ("PageFaultCount", wintypes.DWORD),
                    ("PeakWorkingSetSize", ctypes.c_size_t),
                    ("WorkingSetSize", ctypes.c_size_t),
                    ("QuotaPeakPagedPoolUsage", ctypes.c_size_t),
                    ("QuotaPagedPoolUsage", ctypes.c_size_t),
                    ("QuotaPeakNonPagedPoolUsage", ctypes.c_size_t),
                    ("QuotaNonPagedPoolUsage", ctypes.c_size_t),
                    ("PagefileUsage", ctypes.c_size_t),
                    ("PeakPagefileUsage", ctypes.c_size_t),
                ]

            kernel32 = ctypes.WinDLL("kernel32", use_last_error=True)
            psapi = ctypes.WinDLL("psapi", use_last_error=True)
            kernel32.GetCurrentProcess.restype = wintypes.HANDLE
            psapi.GetProcessMemoryInfo.argtypes = [
                wintypes.HANDLE,
                ctypes.POINTER(Counters),
                wintypes.DWORD,
            ]
            psapi.GetProcessMemoryInfo.restype = wintypes.BOOL
            counters = Counters()
            counters.cb = ctypes.sizeof(Counters)
            if psapi.GetProcessMemoryInfo(
                kernel32.GetCurrentProcess(), ctypes.byref(counters), counters.cb
            ):
                return counters.WorkingSetSize / 1048576
            return None
        for line in Path("/proc/self/status").read_text().splitlines():
            if line.startswith("VmRSS:"):
                return int(line.split()[1]) / 1024
    except Exception:
        return None
    return None


class Results:
    """The lines to copy into spikes/RESULTS.md or paste back to Claude."""

    def __init__(self, test_name: str):
        self.test_name = test_name
        self.lines: list[tuple[str, str]] = []

    def add(self, label: str, value: object) -> None:
        self.lines.append((label, str(value)))

    def get(self, label: str) -> str | None:
        return next((value for name, value in self.lines if name == label), None)

    def text(self) -> str:
        body = "\n".join(f"{label}: {value}" for label, value in self.lines)
        return f"{APP_NAME}, stage 1, {self.test_name}\n{body}"

    def show(self, say: Say = print, save: bool = True) -> None:
        bar = "=" * 64
        say("")
        say(bar)
        say("RESULTS: copy everything between the lines and paste it to Claude")
        say(bar)
        say(self.text())
        say(bar)
        if save:
            try:
                OUT_FOLDER.mkdir(exist_ok=True)
                name = self.test_name.lower().replace(" ", "-").replace(":", "")
                stamp = time.strftime("%Y%m%d-%H%M%S")
                path = OUT_FOLDER / f"{name}-{stamp}.txt"
                path.write_text(self.text() + "\n", encoding="utf-8")
                say(f"A copy is saved in {path}")
            except OSError:
                pass


def run_script(main: Callable[[], Awaitable[object]]) -> None:
    """Run a script's main() and turn Stop and Ctrl+C into plain endings."""
    if hasattr(sys.stdout, "reconfigure"):
        sys.stdout.reconfigure(errors="replace")
    try:
        asyncio.run(main())
    except Stop as stop:
        print()
        print(stop)
        sys.exit(1)
    except KeyboardInterrupt:
        print()
        print("Stopped.")
