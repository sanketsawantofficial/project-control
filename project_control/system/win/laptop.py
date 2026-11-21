"""The laptop's own steps on Windows: sounds, music keys, shortcuts, apps, websites.

Uses only what Windows itself provides (winsound, the MCI player in winmm, SendInput,
os.startfile), so no extra package and nothing that can watch the keyboard: SendInput
only sends.

Not tested in the cloud (no Windows there). The owner's stage 2 steps cover it.
"""

import asyncio
import ctypes
import os
import time
import webbrowser
import winsound
from ctypes import wintypes
from pathlib import Path

from project_control.core.actions import LaptopActionError
from project_control.system.laptop import MEDIA_KEYS, check_website, parse_keys

user32 = ctypes.WinDLL("user32", use_last_error=True)
kernel32 = ctypes.WinDLL("kernel32", use_last_error=True)
winmm = ctypes.WinDLL("winmm")

INPUT_KEYBOARD = 1
KEYEVENTF_EXTENDEDKEY = 0x0001
KEYEVENTF_KEYUP = 0x0002
KEYEVENTF_UNICODE = 0x0004  # send a character itself, whatever the keyboard layout
VK_RETURN = 0x0D
VK_MENU = 0x12  # Alt
SW_RESTORE = 9
SETTLE_SECONDS = 0.08  # after a window comes to the front, before its shortcut is pressed
PROCESS_QUERY_LIMITED_INFORMATION = 0x1000
# Keys Windows wants marked "extended": arrows, Insert, Delete, Home, End, Page Up/Down, Win.
EXTENDED = {0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27, 0x28, 0x2D, 0x2E, 0x5B}
ULONG_PTR = ctypes.c_size_t


class KEYBDINPUT(ctypes.Structure):
    _fields_ = [
        ("wVk", wintypes.WORD),
        ("wScan", wintypes.WORD),
        ("dwFlags", wintypes.DWORD),
        ("time", wintypes.DWORD),
        ("dwExtraInfo", ULONG_PTR),
    ]


class MOUSEINPUT(ctypes.Structure):
    _fields_ = [
        ("dx", wintypes.LONG),
        ("dy", wintypes.LONG),
        ("mouseData", wintypes.DWORD),
        ("dwFlags", wintypes.DWORD),
        ("time", wintypes.DWORD),
        ("dwExtraInfo", ULONG_PTR),
    ]


class HARDWAREINPUT(ctypes.Structure):
    _fields_ = [("uMsg", wintypes.DWORD), ("wParamL", wintypes.WORD), ("wParamH", wintypes.WORD)]


class _INPUTUNION(ctypes.Union):
    _fields_ = [("ki", KEYBDINPUT), ("mi", MOUSEINPUT), ("hi", HARDWAREINPUT)]


class INPUT(ctypes.Structure):
    _anonymous_ = ("u",)
    _fields_ = [("type", wintypes.DWORD), ("u", _INPUTUNION)]


user32.SendInput.argtypes = (wintypes.UINT, ctypes.POINTER(INPUT), ctypes.c_int)
user32.SendInput.restype = wintypes.UINT
winmm.mciSendStringW.argtypes = (wintypes.LPCWSTR, wintypes.LPWSTR, wintypes.UINT, wintypes.HANDLE)
winmm.mciSendStringW.restype = wintypes.DWORD


def press_keys(codes: list[int]) -> None:
    """Press the keys in order, then let go in reverse, like a person would."""
    events = []
    for code in codes:
        events.append(_key(code, up=False))
    for code in reversed(codes):
        events.append(_key(code, up=True))
    array = (INPUT * len(events))(*events)
    sent = user32.SendInput(len(events), array, ctypes.sizeof(INPUT))
    if sent != len(events):
        raise LaptopActionError("Windows blocked the key press. Is an admin window in front?")


def _key(code: int, *, up: bool) -> INPUT:
    flags = (KEYEVENTF_KEYUP if up else 0) | (KEYEVENTF_EXTENDEDKEY if code in EXTENDED else 0)
    item = INPUT(type=INPUT_KEYBOARD)
    item.ki = KEYBDINPUT(wVk=code, wScan=0, dwFlags=flags, time=0, dwExtraInfo=0)
    return item


_ALIAS = "deck_sound"


def play(path: Path) -> None:
    if path.suffix.lower() == ".wav":
        winsound.PlaySound(
            str(path), winsound.SND_FILENAME | winsound.SND_ASYNC | winsound.SND_NODEFAULT
        )
        return
    # MP3 and other formats: Windows' own MCI player. Stop the last sound first.
    winmm.mciSendStringW(f"close {_ALIAS}", None, 0, None)
    if '"' in str(path):
        raise LaptopActionError("That sound's file name has a quote mark in it. Rename it.")
    for command in (f'open "{path}" type mpegvideo alias {_ALIAS}', f"play {_ALIAS}"):
        if winmm.mciSendStringW(command, None, 0, None) != 0:
            raise LaptopActionError(f"Windows couldn't play {path.name}. Try a .wav or .mp3 file.")


# Typing text and finding windows

WNDENUMPROC = ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)
user32.EnumWindows.argtypes = (WNDENUMPROC, wintypes.LPARAM)
user32.IsWindowVisible.argtypes = (wintypes.HWND,)
user32.GetWindowTextLengthW.argtypes = (wintypes.HWND,)
user32.GetWindowTextW.argtypes = (wintypes.HWND, wintypes.LPWSTR, ctypes.c_int)
user32.GetWindowThreadProcessId.argtypes = (wintypes.HWND, ctypes.POINTER(wintypes.DWORD))
user32.IsIconic.argtypes = (wintypes.HWND,)
user32.ShowWindow.argtypes = (wintypes.HWND, ctypes.c_int)
user32.SetForegroundWindow.argtypes = (wintypes.HWND,)
user32.GetForegroundWindow.restype = wintypes.HWND
user32.LockWorkStation.restype = wintypes.BOOL
kernel32.OpenProcess.argtypes = (wintypes.DWORD, wintypes.BOOL, wintypes.DWORD)
kernel32.OpenProcess.restype = wintypes.HANDLE
kernel32.QueryFullProcessImageNameW.argtypes = (
    wintypes.HANDLE,
    wintypes.DWORD,
    wintypes.LPWSTR,
    ctypes.POINTER(wintypes.DWORD),
)
kernel32.CloseHandle.argtypes = (wintypes.HANDLE,)


def type_text(text: str) -> None:
    """Type the text as characters, so any language and any keyboard layout works."""
    events = []
    for char in text.replace("\r\n", "\n"):
        if char == "\n":
            events += [_key(VK_RETURN, up=False), _key(VK_RETURN, up=True)]
            continue
        data = char.encode("utf-16-le")
        for i in range(0, len(data), 2):  # characters outside the BMP are two units
            unit = int.from_bytes(data[i : i + 2], "little")
            for flags in (KEYEVENTF_UNICODE, KEYEVENTF_UNICODE | KEYEVENTF_KEYUP):
                item = INPUT(type=INPUT_KEYBOARD)
                item.ki = KEYBDINPUT(wVk=0, wScan=unit, dwFlags=flags, time=0, dwExtraInfo=0)
                events.append(item)
    if not events:
        return
    array = (INPUT * len(events))(*events)
    if user32.SendInput(len(events), array, ctypes.sizeof(INPUT)) != len(events):
        raise LaptopActionError("Windows blocked the typing. Is an admin window in front?")


def _program_of(hwnd: int) -> str:
    pid = wintypes.DWORD()
    user32.GetWindowThreadProcessId(hwnd, ctypes.byref(pid))
    handle = kernel32.OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, False, pid.value)
    if not handle:
        return ""
    try:
        size = wintypes.DWORD(1024)
        buffer = ctypes.create_unicode_buffer(size.value)
        if not kernel32.QueryFullProcessImageNameW(handle, 0, buffer, ctypes.byref(size)):
            return ""
        return Path(buffer.value).name.lower()
    finally:
        kernel32.CloseHandle(handle)


def find_window(targets: tuple[str, ...]) -> int | None:
    """The first visible window whose program (and title words, if given) match a target."""
    wanted = []
    for target in targets:
        program, _, words = target.partition("|")
        wanted.append((program.lower(), words.lower()))
    found: list[tuple[int, int, int]] = []  # (which target, place from the top, window)

    def look(hwnd: int, _param: int) -> bool:
        if not user32.IsWindowVisible(hwnd):
            return True
        length = user32.GetWindowTextLengthW(hwnd)
        if length == 0:
            return True
        title_buffer = ctypes.create_unicode_buffer(length + 1)
        user32.GetWindowTextW(hwnd, title_buffer, length + 1)
        title = title_buffer.value.lower()
        program = _program_of(hwnd)
        for rank, (name, words) in enumerate(wanted):
            if program == name and (not words or words in title):
                found.append((rank, len(found), hwnd))
                break
        return True

    # Windows lists windows front to back, so of equal matches the last one used wins.
    user32.EnumWindows(WNDENUMPROC(look), 0)
    return min(found)[2] if found else None


def bring_to_front(hwnd: int) -> bool:
    if user32.GetForegroundWindow() == hwnd:
        return True  # already in front: no Alt tap, which would open a browser's menu
    if user32.IsIconic(hwnd):
        user32.ShowWindow(hwnd, SW_RESTORE)
    # Windows lets a program take the front only after a key press. A lone Alt tap
    # satisfies that rule; it lands on the window being left, before the switch.
    press_keys([VK_MENU])
    user32.SetForegroundWindow(hwnd)
    for _ in range(20):
        if user32.GetForegroundWindow() == hwnd:
            time.sleep(SETTLE_SECONDS)  # let the app put its focus back before keys arrive
            return True
        time.sleep(0.01)
    return False


def front_program() -> str:
    """The file name of the program whose window is in front, or ""."""
    hwnd = user32.GetForegroundWindow()
    return _program_of(hwnd) if hwnd else ""


def open_programs() -> list[str]:
    """File names of programs with a visible, titled window."""
    names: set[str] = set()

    def look(hwnd: int, _param: int) -> bool:
        if user32.IsWindowVisible(hwnd) and user32.GetWindowTextLengthW(hwnd):
            program = _program_of(hwnd)
            if program:
                names.add(program)
        return True

    user32.EnumWindows(WNDENUMPROC(look), 0)
    return sorted(names)


class WindowsLaptop:
    async def play_sound(self, file: str) -> None:
        path = Path(file)
        if not path.is_file():
            raise LaptopActionError(f"{path.name} isn't there any more")
        await asyncio.to_thread(play, path)

    async def media(self, key: str) -> None:
        await asyncio.to_thread(press_keys, [MEDIA_KEYS[key]])

    async def hotkey(self, keys: str) -> None:
        await asyncio.to_thread(press_keys, parse_keys(keys))

    async def open_app(self, path: str) -> None:
        if not Path(path).exists():
            raise LaptopActionError(f"{Path(path).name} isn't there any more")
        try:
            await asyncio.to_thread(os.startfile, path)  # type: ignore[attr-defined]
        except OSError as error:
            raise LaptopActionError(f"Windows couldn't open {Path(path).name}") from error

    async def open_website(self, url: str) -> None:
        check_website(url)
        if not await asyncio.to_thread(webbrowser.open, url):
            raise LaptopActionError("No web browser opened")

    async def type_text(self, text: str) -> None:
        await asyncio.to_thread(type_text, text)

    async def lock(self) -> None:
        if not await asyncio.to_thread(user32.LockWorkStation):
            raise LaptopActionError("Windows didn't lock")

    async def mic_everywhere(self, change: str) -> bool | None:
        from project_control.system.win.mic import microphone

        try:
            return await asyncio.to_thread(microphone, change)
        except OSError as error:  # COM errors are OSErrors
            raise LaptopActionError("Windows didn't change the microphone") from error

    async def focus_app(self, targets: tuple[str, ...]) -> bool:
        def find_and_raise() -> bool:
            hwnd = find_window(targets)
            return bool(hwnd) and bring_to_front(hwnd)

        return await asyncio.to_thread(find_and_raise)

    async def front_app(self) -> str:
        return await asyncio.to_thread(front_program)

    async def running_apps(self) -> list[str]:
        return await asyncio.to_thread(open_programs)
