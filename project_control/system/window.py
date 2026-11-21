"""Open the app's own window.

On Windows: a program window of its own (appwindow.py: pywebview with Microsoft WebView2),
in its own small process. If that can't start, Microsoft Edge in app mode, with no tabs
and no address bar. Either way the window keeps its own small profile in the settings
folder, so it never mixes with the person's browsing. Elsewhere, or if Edge is missing,
the default browser opens the same page.

If the window is already open, it comes to the front instead of opening twice.
"""

import importlib.util
import os
import subprocess
import sys
import webbrowser
from pathlib import Path

from project_control import APP_NAME
from project_control.constants import WINDOW_SIZE

DETACHED = 0x00000008 | 0x00000200  # DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP


def find_edge(env: dict[str, str] | None = None) -> Path | None:
    env = dict(os.environ if env is None else env)
    for base in ("ProgramFiles(x86)", "ProgramFiles", "LOCALAPPDATA"):
        root = env.get(base)
        if root:
            candidate = Path(root) / "Microsoft" / "Edge" / "Application" / "msedge.exe"
            if candidate.is_file():
                return candidate
    return None


def edge_command(edge: Path, url: str, profile: Path) -> list[str]:
    return [
        str(edge),
        f"--app={url}",
        f"--user-data-dir={profile}",
        f"--window-size={WINDOW_SIZE}",
        "--no-first-run",
        "--no-default-browser-check",
        "--disable-sync",
        "--disable-extensions",
    ]


def own_window_command(url: str, profile: Path, icon: str = "") -> list[str] | None:
    """How to start the app's own window, or None where it can't (not Windows, no pywebview)."""
    if sys.platform != "win32" or importlib.util.find_spec("webview") is None:
        return None
    python = Path(sys.executable)
    own = python.with_name(f"{APP_NAME}.exe")  # the app's own name and icon (build_windows)
    quiet = python.with_name("pythonw.exe")  # no black console window
    exe = own if own.exists() else (quiet if quiet.exists() else python)
    command = [str(exe), "-m", "project_control.system.appwindow"]
    command += [url, "--storage", str(profile / "own")]
    if icon:
        command += ["--icon", icon]
    return command


def bring_to_front() -> bool:
    """The app's window, if one is open already: shown and brought to the front."""
    if sys.platform != "win32":
        return False
    import ctypes

    user32 = ctypes.WinDLL("user32")
    found = user32.FindWindowW(None, APP_NAME)
    if not found:
        return False
    user32.ShowWindow(found, 9)  # SW_RESTORE: back from minimised
    user32.SetForegroundWindow(found)
    return True


def open_window(url: str, profile: Path | None = None, icon: str = "") -> str:
    """Open the app window. Returns how: "front", "own", "edge" or "browser"."""
    if bring_to_front():
        return "front"
    command = own_window_command(url, profile, icon) if profile is not None else None
    if command is not None:
        profile.mkdir(parents=True, exist_ok=True)
        _detached(command)
        return "own"
    return open_edge_or_browser(url, profile)


def open_edge_or_browser(url: str, profile: Path | None = None) -> str:
    """The window before the app had its own: Edge in app mode, or the default browser."""
    edge = find_edge() if sys.platform == "win32" else None
    if edge is not None and profile is not None:
        profile.mkdir(parents=True, exist_ok=True)
        _detached(edge_command(edge, url, profile))
        return "edge"
    webbrowser.open(url)
    return "browser"


def _detached(command: list[str]) -> None:
    subprocess.Popen(  # noqa: S603 - our own Python or Edge, our own local address
        command,
        creationflags=DETACHED if sys.platform == "win32" else 0,
        stdin=subprocess.DEVNULL,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
        close_fds=True,
    )
