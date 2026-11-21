"""The app's own window on Windows: a real program window, not a browser.

Run as its own small process (`pythonw -m project_control.system.appwindow URL`), so the
deck itself never waits on the window: close the window and the phone keeps working;
the window crashing never stops the deck. It shows the same page as before, in Microsoft
WebView2 (part of Windows 10 and 11) through pywebview.

Closing the window asks once: keep the deck running in the background, or quit. The page
remembers the answer and tells this process (`set_close`), so the close button never has
to ask the page anything while Windows waits.

If pywebview or WebView2 is missing, the Edge app window opens instead (window.py).
"""

from __future__ import annotations

import argparse
import json
import sys
import threading
import urllib.parse
import urllib.request
from pathlib import Path
from typing import Any

from project_control import APP_NAME
from project_control.constants import WINDOW_SIZE

CLOSE_CHOICES = ("ask", "keep", "quit")


class Bridge:
    """What the page may ask of this window. Kept to the minimum."""

    def __init__(self, url: str) -> None:
        self.url = url
        self.window: Any = None
        self.on_close = "ask"
        self.closing_for_real = False

    def set_close(self, choice: str) -> str:
        """The person's answer to "what should closing the window do?"."""
        self.on_close = choice if choice in CLOSE_CHOICES else "ask"
        return self.on_close

    def close(self, quit_app: bool = False) -> None:
        """Close the window now; with `quit_app`, the page already asked the app to stop."""
        self.closing_for_real = True
        threading.Thread(target=self.window.destroy, daemon=True).start()

    def minimize(self) -> None:
        self.window.minimize()

    # The window's close button

    def closing(self) -> bool:
        """False keeps the window open. Runs while Windows waits: never call the page here."""
        if self.closing_for_real or self.on_close == "keep":
            return True
        if self.on_close == "quit":
            self.closing_for_real = True
            threading.Thread(target=quit_app, args=(self.url,), daemon=True).start()
            return True
        # "ask": keep the window and let the page show its question, after this returns.
        threading.Thread(
            target=self.window.evaluate_js,
            args=("window.deckAskClose && window.deckAskClose()",),
            daemon=True,
        ).start()
        return False


def quit_app(url: str) -> None:
    """Ask the running app to stop, as the page's Quit button does."""
    parts = urllib.parse.urlsplit(url)
    token = urllib.parse.parse_qs(parts.query).get("t", [""])[0]
    origin = f"{parts.scheme}://{parts.netloc}"
    request = urllib.request.Request(  # noqa: S310 - our own app on this laptop
        origin + "/api/do",
        data=json.dumps({"t": token, "what": "quit"}).encode(),
        headers={"Content-Type": "application/json", "Origin": origin},
        method="POST",
    )
    try:
        urllib.request.urlopen(request, timeout=3).close()  # noqa: S310
    except OSError:
        pass  # already stopped


def own_identity() -> None:
    """Windows groups the taskbar button by this name: our app, not "Python"."""
    if sys.platform == "win32":
        import ctypes

        ctypes.windll.shell32.SetCurrentProcessExplicitAppUserModelID(
            "".join(ch for ch in APP_NAME if ch.isalnum()) + ".Window"
        )


def set_icon(icon: str) -> None:
    """Our icon on the window and its taskbar button (pywebview shows Python's otherwise)."""
    if sys.platform != "win32" or not icon:
        return
    import ctypes

    user32 = ctypes.windll.user32
    user32.LoadImageW.restype = ctypes.c_void_p
    user32.FindWindowW.restype = ctypes.c_void_p
    user32.SendMessageW.argtypes = (
        ctypes.c_void_p,
        ctypes.c_uint,
        ctypes.c_size_t,
        ctypes.c_void_p,
    )
    found = user32.FindWindowW(None, APP_NAME)
    if not found:
        return
    image_icon, load_from_file, set_icon_message = 1, 0x10, 0x0080
    for size, which in ((16, 0), (32, 1)):  # ICON_SMALL, ICON_BIG
        handle = user32.LoadImageW(None, icon, image_icon, size, size, load_from_file)
        if handle:
            user32.SendMessageW(found, set_icon_message, which, handle)


def window_size() -> tuple[int, int]:
    width, height = (int(n) for n in WINDOW_SIZE.split(","))
    return width, height


def run(url: str, storage: Path | None, icon: str = "") -> int:
    """Show the window until it closes. Returns 0, or 2 if it couldn't open here."""
    try:
        import webview  # pywebview: Windows only (requirements.txt)
    except ImportError:
        return 2
    bridge = Bridge(url)
    width, height = window_size()
    try:
        window = webview.create_window(
            APP_NAME,
            url,
            js_api=bridge,
            width=width,
            height=height,
            min_size=(760, 540),
            background_color="#0E0E0F",
            text_select=False,
        )
        bridge.window = window
        window.events.closing += bridge.closing
        window.events.shown += lambda: set_icon(icon)
        options: dict[str, Any] = {"gui": "edgechromium", "private_mode": False}
        if storage is not None:
            storage.mkdir(parents=True, exist_ok=True)
            options["storage_path"] = str(storage)  # the tour, the page, kept between starts
        own_identity()
        webview.start(**options)
    except Exception as problem:  # noqa: BLE001 - no WebView2: the Edge window instead
        print(f"The app window couldn't open ({problem}).", file=sys.stderr)
        return 2
    return 0


def main(argv: list[str] | None = None) -> None:
    parser = argparse.ArgumentParser(prog="python -m project_control.system.appwindow")
    parser.add_argument("url")
    parser.add_argument("--storage", type=Path)
    parser.add_argument("--icon", default="")
    args = parser.parse_args(argv)
    if run(args.url, args.storage, args.icon) == 2:
        from project_control.system.window import open_edge_or_browser

        open_edge_or_browser(args.url, args.storage)


if __name__ == "__main__":
    main()
