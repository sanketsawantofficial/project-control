"""The tray icon and the laptop keyboard's Panic shortcut, on Windows.

- Tray menu: Open (the app window), Panic, Undo, Quit. A double-click opens the window.
- Ctrl+Alt+P is Panic and Ctrl+Alt+U is Undo, from any window, so Panic works even
  when the Wi-Fi or the phone doesn't. RegisterHotKey tells Windows about these two
  shortcuts only; the app never sees any other key.

Runs in its own thread with a hidden window, as Windows requires. Not tested in the
cloud (no Windows there). The owner's stage 2 steps cover it.
"""

import asyncio
import ctypes
import logging
import threading
from collections.abc import Callable
from ctypes import wintypes
from typing import Any

from project_control import APP_NAME
from project_control.system.window import open_window

log = logging.getLogger(__name__)

user32 = ctypes.WinDLL("user32", use_last_error=True)
shell32 = ctypes.WinDLL("shell32", use_last_error=True)
kernel32 = ctypes.WinDLL("kernel32", use_last_error=True)

LRESULT = ctypes.c_ssize_t
WNDPROC = ctypes.WINFUNCTYPE(
    LRESULT, wintypes.HWND, wintypes.UINT, wintypes.WPARAM, wintypes.LPARAM
)

WM_DESTROY = 0x0002
WM_CLOSE = 0x0010
WM_COMMAND = 0x0111
WM_HOTKEY = 0x0312
WM_LBUTTONUP = 0x0202
WM_RBUTTONUP = 0x0205
WM_LBUTTONDBLCLK = 0x0203
WM_APP = 0x8000
WM_TRAY = WM_APP + 1

MOD_ALT = 0x0001
MOD_CONTROL = 0x0002
MOD_NOREPEAT = 0x4000

NIM_ADD = 0
NIM_DELETE = 2
NIF_MESSAGE = 0x1
NIF_ICON = 0x2
NIF_TIP = 0x4
IDI_APPLICATION = 32512
TPM_RETURNCMD = 0x0100
TPM_NONOTIFY = 0x0080
MF_STRING = 0x0000
MF_SEPARATOR = 0x0800

HOTKEY_PANIC, HOTKEY_UNDO = 1, 2
MENU_SETUP, MENU_PANIC, MENU_UNDO, MENU_QUIT = 1, 2, 3, 4
SHORTCUTS = {HOTKEY_PANIC: ("P", "Panic"), HOTKEY_UNDO: ("U", "Undo")}


class WNDCLASSW(ctypes.Structure):
    _fields_ = [
        ("style", wintypes.UINT),
        ("lpfnWndProc", WNDPROC),
        ("cbClsExtra", ctypes.c_int),
        ("cbWndExtra", ctypes.c_int),
        ("hInstance", wintypes.HINSTANCE),
        ("hIcon", wintypes.HICON),
        ("hCursor", wintypes.HANDLE),
        ("hbrBackground", wintypes.HBRUSH),
        ("lpszMenuName", wintypes.LPCWSTR),
        ("lpszClassName", wintypes.LPCWSTR),
    ]


class GUID(ctypes.Structure):
    _fields_ = [
        ("Data1", wintypes.DWORD),
        ("Data2", wintypes.WORD),
        ("Data3", wintypes.WORD),
        ("Data4", ctypes.c_ubyte * 8),
    ]


class NOTIFYICONDATAW(ctypes.Structure):
    _fields_ = [
        ("cbSize", wintypes.DWORD),
        ("hWnd", wintypes.HWND),
        ("uID", wintypes.UINT),
        ("uFlags", wintypes.UINT),
        ("uCallbackMessage", wintypes.UINT),
        ("hIcon", wintypes.HICON),
        ("szTip", wintypes.WCHAR * 128),
        ("dwState", wintypes.DWORD),
        ("dwStateMask", wintypes.DWORD),
        ("szInfo", wintypes.WCHAR * 256),
        ("uVersion", wintypes.UINT),
        ("szInfoTitle", wintypes.WCHAR * 64),
        ("dwInfoFlags", wintypes.DWORD),
        ("guidItem", GUID),
        ("hBalloonIcon", wintypes.HICON),
    ]


user32.DefWindowProcW.argtypes = (wintypes.HWND, wintypes.UINT, wintypes.WPARAM, wintypes.LPARAM)
user32.DefWindowProcW.restype = LRESULT
user32.RegisterClassW.argtypes = (ctypes.POINTER(WNDCLASSW),)
user32.RegisterClassW.restype = wintypes.ATOM
user32.CreateWindowExW.argtypes = (
    wintypes.DWORD,
    wintypes.LPCWSTR,
    wintypes.LPCWSTR,
    wintypes.DWORD,
    ctypes.c_int,
    ctypes.c_int,
    ctypes.c_int,
    ctypes.c_int,
    wintypes.HWND,
    wintypes.HMENU,
    wintypes.HINSTANCE,
    wintypes.LPVOID,
)
user32.CreateWindowExW.restype = wintypes.HWND
user32.RegisterHotKey.argtypes = (wintypes.HWND, ctypes.c_int, wintypes.UINT, wintypes.UINT)
user32.UnregisterHotKey.argtypes = (wintypes.HWND, ctypes.c_int)
user32.LoadIconW.argtypes = (wintypes.HINSTANCE, wintypes.LPVOID)
user32.LoadIconW.restype = wintypes.HICON
user32.CreatePopupMenu.restype = wintypes.HMENU
user32.AppendMenuW.argtypes = (wintypes.HMENU, wintypes.UINT, ctypes.c_size_t, wintypes.LPCWSTR)
user32.TrackPopupMenu.argtypes = (
    wintypes.HMENU,
    wintypes.UINT,
    ctypes.c_int,
    ctypes.c_int,
    ctypes.c_int,
    wintypes.HWND,
    wintypes.LPVOID,
)
user32.TrackPopupMenu.restype = wintypes.BOOL
user32.DestroyMenu.argtypes = (wintypes.HMENU,)
user32.GetCursorPos.argtypes = (ctypes.POINTER(wintypes.POINT),)
user32.SetForegroundWindow.argtypes = (wintypes.HWND,)
user32.PostMessageW.argtypes = (wintypes.HWND, wintypes.UINT, wintypes.WPARAM, wintypes.LPARAM)
user32.DestroyWindow.argtypes = (wintypes.HWND,)
user32.GetMessageW.argtypes = (
    ctypes.POINTER(wintypes.MSG),
    wintypes.HWND,
    wintypes.UINT,
    wintypes.UINT,
)
user32.TranslateMessage.argtypes = (ctypes.POINTER(wintypes.MSG),)
user32.DispatchMessageW.argtypes = (ctypes.POINTER(wintypes.MSG),)
shell32.Shell_NotifyIconW.argtypes = (wintypes.DWORD, ctypes.POINTER(NOTIFYICONDATAW))
shell32.Shell_NotifyIconW.restype = wintypes.BOOL
kernel32.GetModuleHandleW.argtypes = (wintypes.LPCWSTR,)
kernel32.GetModuleHandleW.restype = wintypes.HMODULE
user32.LoadImageW.argtypes = (
    wintypes.HINSTANCE,
    wintypes.LPCWSTR,
    wintypes.UINT,
    ctypes.c_int,
    ctypes.c_int,
    wintypes.UINT,
)
user32.LoadImageW.restype = wintypes.HANDLE
IMAGE_ICON = 1
LR_LOADFROMFILE = 0x10


class Tray:
    def __init__(
        self,
        hub: Any,
        server: Any,
        loop: asyncio.AbstractEventLoop,
        quit_app: Callable[[], None],
        icon_path: str = "",
    ):
        self.icon_path = icon_path
        self.hub = hub
        self.server = server
        self.loop = loop
        self.quit_app = quit_app
        self.hwnd: int | None = None
        self._proc = WNDPROC(self._window_proc)  # kept, or Windows would call freed memory
        self._thread = threading.Thread(target=self._run, name="tray", daemon=True)

    def start(self) -> None:
        self._thread.start()

    def stop(self) -> None:
        if self.hwnd:
            user32.PostMessageW(self.hwnd, WM_CLOSE, 0, 0)

    # Inside the tray thread

    def _run(self) -> None:
        instance = kernel32.GetModuleHandleW(None)
        window_class = WNDCLASSW()
        window_class.lpfnWndProc = self._proc
        window_class.hInstance = instance
        window_class.lpszClassName = "DeckTrayWindow"
        user32.RegisterClassW(ctypes.byref(window_class))
        self.hwnd = user32.CreateWindowExW(
            0, "DeckTrayWindow", APP_NAME, 0, 0, 0, 0, 0, None, None, instance, None
        )
        if not self.hwnd:
            log.warning("The tray icon couldn't start")
            return
        self._icon(NIM_ADD)
        for number, (letter, name) in SHORTCUTS.items():
            if not user32.RegisterHotKey(
                self.hwnd, number, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, ord(letter)
            ):
                print(f"Ctrl+Alt+{letter} is taken by another app, so {name} has no shortcut.")
            else:
                print(f"{name} on this laptop: Ctrl+Alt+{letter}")
        message = wintypes.MSG()
        while user32.GetMessageW(ctypes.byref(message), None, 0, 0) > 0:
            user32.TranslateMessage(ctypes.byref(message))
            user32.DispatchMessageW(ctypes.byref(message))

    def _icon(self, action: int) -> None:
        data = NOTIFYICONDATAW()
        data.cbSize = ctypes.sizeof(NOTIFYICONDATAW)
        data.hWnd = self.hwnd
        data.uID = 1
        data.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP
        data.uCallbackMessage = WM_TRAY
        icon = None
        if self.icon_path:
            icon = user32.LoadImageW(None, self.icon_path, IMAGE_ICON, 16, 16, LR_LOADFROMFILE)
        data.hIcon = icon or user32.LoadIconW(None, ctypes.c_void_p(IDI_APPLICATION))
        data.szTip = f"{APP_NAME}: stream controller"[:127]
        shell32.Shell_NotifyIconW(action, ctypes.byref(data))

    def _window_proc(self, hwnd: int, message: int, wparam: int, lparam: int) -> int:
        try:
            if message == WM_HOTKEY:
                self._do(MENU_PANIC if wparam == HOTKEY_PANIC else MENU_UNDO)
                return 0
            if message == WM_TRAY and lparam == WM_LBUTTONDBLCLK:
                self._do(MENU_SETUP)
                return 0
            if message == WM_TRAY and lparam in (WM_RBUTTONUP, WM_LBUTTONUP):
                self._menu(hwnd)
                return 0
            if message == WM_CLOSE:
                for number in SHORTCUTS:
                    user32.UnregisterHotKey(hwnd, number)
                self._icon(NIM_DELETE)
                user32.DestroyWindow(hwnd)
                return 0
            if message == WM_DESTROY:
                user32.PostQuitMessage(0)
                return 0
        except Exception:  # a crash here must never take Windows' message loop down
            log.exception("Tray problem")
        return user32.DefWindowProcW(hwnd, message, wparam, lparam)

    def _menu(self, hwnd: int) -> None:
        menu = user32.CreatePopupMenu()
        user32.AppendMenuW(menu, MF_STRING, MENU_SETUP, f"Open {APP_NAME}")
        user32.AppendMenuW(menu, MF_SEPARATOR, 0, None)
        user32.AppendMenuW(menu, MF_STRING, MENU_PANIC, "Panic\tCtrl+Alt+P")
        user32.AppendMenuW(menu, MF_STRING, MENU_UNDO, "Undo\tCtrl+Alt+U")
        user32.AppendMenuW(menu, MF_SEPARATOR, 0, None)
        user32.AppendMenuW(menu, MF_STRING, MENU_QUIT, f"Quit {APP_NAME} (the stream carries on)")
        point = wintypes.POINT()
        user32.GetCursorPos(ctypes.byref(point))
        user32.SetForegroundWindow(hwnd)
        choice = user32.TrackPopupMenu(
            menu, TPM_RETURNCMD | TPM_NONOTIFY, point.x, point.y, 0, hwnd, None
        )
        user32.DestroyMenu(menu)
        if choice:
            self._do(choice)

    def _do(self, choice: int) -> None:
        """Hand the choice to the app's event loop; never wait for it here."""
        if choice == MENU_SETUP:
            open_window(self.server.app_url, self.server.window_profile, self.server.window_icon)
        elif choice == MENU_PANIC:
            self.loop.call_soon_threadsafe(_spawn, self.hub.panic, "Panic")
        elif choice == MENU_UNDO:
            self.loop.call_soon_threadsafe(_spawn, self.hub.undo, "Undo")
        elif choice == MENU_QUIT:
            self.loop.call_soon_threadsafe(self.quit_app)


def _spawn(make: Callable[[], Any], name: str) -> None:
    async def run() -> None:
        outcome = await make()
        print(f"{name}: {outcome.text}")

    asyncio.ensure_future(run())


def start_tray(hub: Any, server: Any, loop: asyncio.AbstractEventLoop, icon_path: str = "") -> Tray:
    task = asyncio.current_task()
    tray = Tray(hub, server, loop, task.cancel if task else lambda: None, icon_path)
    tray.start()
    return tray
