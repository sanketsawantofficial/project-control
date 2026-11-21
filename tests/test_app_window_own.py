"""The app's own window on Windows (system/appwindow.py) and quitting the app.

pywebview and WebView2 exist on Windows only, so the window itself is tried by the owner;
here: what its close button decides, and that its Quit reaches the running app.
"""

import asyncio
import socket
import sys

from project_control.system import appwindow, window


class FakeWindow:
    def __init__(self):
        self.js: list[str] = []
        self.destroyed = False

    def evaluate_js(self, script):
        self.js.append(script)

    def destroy(self):
        self.destroyed = True


def wait_for(check, seconds=2.0):
    import time

    end = time.monotonic() + seconds
    while time.monotonic() < end and not check():
        time.sleep(0.01)
    return check()


def test_closing_asks_first_then_remembers(monkeypatch):
    quits = []
    monkeypatch.setattr(appwindow, "quit_app", quits.append)
    bridge = appwindow.Bridge("http://127.0.0.1:1/app?t=k")
    bridge._window = FakeWindow()

    assert bridge._closing() is False  # "ask": the window stays and the page asks
    assert wait_for(lambda: bridge._window.js == ["window.deckAskClose && window.deckAskClose()"])

    assert bridge.set_close("keep") == "keep"
    assert bridge._closing() is True and quits == []  # closes; the app keeps running

    bridge.set_close("quit")
    assert bridge._closing() is True
    assert wait_for(lambda: quits == ["http://127.0.0.1:1/app?t=k"])

    assert bridge.set_close("anything else") == "ask"


def test_the_page_closes_the_window_for_real():
    bridge = appwindow.Bridge("http://127.0.0.1:1/app?t=k")
    bridge._window = FakeWindow()
    bridge.close(True)
    assert wait_for(lambda: bridge._window.destroyed)
    assert bridge._closing() is True  # no second question


async def test_quit_from_the_window_reaches_the_app(tmp_path):
    from project_control.core.actions import FakeLaptop
    from project_control.core.hub import Hub
    from project_control.core.settings import Settings
    from project_control.link.pairing import PairedPhones
    from project_control.web.server import Server

    server = Server(Hub(Settings(), FakeLaptop()), PairedPhones(tmp_path / "phones.json"))
    stopped = asyncio.Event()
    server.quit_app = stopped.set
    with socket.socket() as probe:
        probe.bind(("127.0.0.1", 0))
        port = probe.getsockname()[1]
    runner = await server.serve([], port)
    try:
        await asyncio.to_thread(appwindow.quit_app, server.app_url)
        await asyncio.wait_for(stopped.wait(), 3)
    finally:
        await runner.cleanup()


async def test_quit_without_a_running_app_does_nothing():
    await asyncio.to_thread(appwindow.quit_app, "http://127.0.0.1:9/app?t=k")  # no error


def test_off_windows_the_own_window_isnt_tried(tmp_path):
    if sys.platform != "win32":
        assert window.own_window_command("http://x", tmp_path) is None
        assert window.bring_to_front() is False


def test_the_own_window_command(monkeypatch, tmp_path):
    monkeypatch.setattr(window.sys, "platform", "win32")
    monkeypatch.setattr(window.importlib.util, "find_spec", lambda name: object())
    command = window.own_window_command("http://127.0.0.1:8765/app?t=x", tmp_path, "icon.ico")
    assert command[1:3] == ["-m", "project_control.system.appwindow"]
    assert "http://127.0.0.1:8765/app?t=x" in command
    assert command[command.index("--storage") + 1] == str(tmp_path / "own")
    assert command[-2:] == ["--icon", "icon.ico"]


def test_the_page_sees_only_what_it_may_call():
    """pywebview walks every public attribute; a public window once froze the app."""
    bridge = appwindow.Bridge("http://127.0.0.1:1/app?t=k")
    bridge._window = FakeWindow()
    public = sorted(name for name in dir(bridge) if not name.startswith("_"))
    assert public == ["close", "efficiency", "minimize", "set_close"]
    assert all(callable(getattr(bridge, name)) for name in public)


def test_efficiency_mode_is_windows_only():
    if sys.platform != "win32":
        assert appwindow.efficiency_mode(True) is False
