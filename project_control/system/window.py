"""Open the app's own window: Microsoft Edge in app mode, with no tabs and no address bar.

Edge is part of Windows 10 and 11, so nothing extra is installed. The window uses its own
small profile in the settings folder, so it never mixes with the person's browsing.
Elsewhere, or if Edge is missing, the default browser opens the same page.
"""

import os
import subprocess
import sys
import webbrowser
from pathlib import Path

from project_control.constants import WINDOW_SIZE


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


def open_window(url: str, profile: Path | None = None) -> str:
    """Open the app window. Returns how: "edge" or "browser"."""
    edge = find_edge() if sys.platform == "win32" else None
    if edge is not None and profile is not None:
        profile.mkdir(parents=True, exist_ok=True)
        flags = 0x00000008 | 0x00000200  # DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP
        subprocess.Popen(  # noqa: S603 - Edge from Program Files, our own local address
            edge_command(edge, url, profile),
            creationflags=flags,
            stdin=subprocess.DEVNULL,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
            close_fds=True,
        )
        return "edge"
    webbrowser.open(url)
    return "browser"
