"""The laptop's own steps on Windows: sounds, music keys, shortcuts, apps, websites.

Uses only what Windows itself provides (winsound, the MCI player in winmm, SendInput,
os.startfile), so no extra package and nothing that can watch the keyboard: SendInput
only sends.

Not tested in the cloud (no Windows there). The owner's stage 2 steps cover it.
"""

import asyncio
import ctypes
import os
import webbrowser
import winsound
from ctypes import wintypes
from pathlib import Path

from project_control.core.actions import LaptopActionError
from project_control.system.laptop import MEDIA_KEYS, check_website, parse_keys

user32 = ctypes.WinDLL("user32", use_last_error=True)
winmm = ctypes.WinDLL("winmm")

INPUT_KEYBOARD = 1
KEYEVENTF_EXTENDEDKEY = 0x0001
KEYEVENTF_KEYUP = 0x0002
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
