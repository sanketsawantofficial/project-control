"""The laptop's own steps: sounds, music keys, shortcuts, apps and websites.

The Windows code lives in project_control/win/ and is loaded only on Windows. Everything
here is plain Python, so it is tested on any computer.

We only ever send key presses and open things the streamer set up on the laptop. Nothing
here watches the keyboard.
"""

import sys
import webbrowser

from project_control.core.actions import Laptop, LaptopActionError

# Windows virtual-key codes for the names a shortcut can use.
NAMED_KEYS = {
    "ctrl": 0x11,
    "control": 0x11,
    "shift": 0x10,
    "alt": 0x12,
    "win": 0x5B,
    "enter": 0x0D,
    "return": 0x0D,
    "space": 0x20,
    "tab": 0x09,
    "esc": 0x1B,
    "escape": 0x1B,
    "backspace": 0x08,
    "delete": 0x2E,
    "del": 0x2E,
    "insert": 0x2D,
    "home": 0x24,
    "end": 0x23,
    "pageup": 0x21,
    "pagedown": 0x22,
    "up": 0x26,
    "down": 0x28,
    "left": 0x25,
    "right": 0x27,
    "printscreen": 0x2C,
    "pause": 0x13,
    "numlock": 0x90,
    "scrolllock": 0x91,
    "minus": 0xBD,
    "plus": 0xBB,
    "comma": 0xBC,
    "period": 0xBE,
    "backslash": 0xDC,
    "slash": 0xBF,
    "semicolon": 0xBA,
    "openbracket": 0xDB,
    "closebracket": 0xDD,
}
for _number in range(1, 25):
    NAMED_KEYS[f"f{_number}"] = 0x6F + _number
for _number in range(10):
    NAMED_KEYS[f"num{_number}"] = 0x60 + _number

MODIFIERS = {0x10, 0x11, 0x12, 0x5B}

MEDIA_KEYS = {
    "play_pause": 0xB3,
    "next": 0xB0,
    "previous": 0xB1,
    "volume_up": 0xAF,
    "volume_down": 0xAE,
    "volume_mute": 0xAD,
}


def parse_keys(text: str) -> list[int]:
    """'ctrl+shift+m' -> the key codes to press in order. Raises LaptopActionError."""
    parts = [part.strip().lower() for part in text.split("+")]
    if not parts or any(not part for part in parts):
        raise LaptopActionError(f"{text!r} isn't a shortcut. Write it like ctrl+shift+m.")
    codes = []
    for part in parts:
        if part in NAMED_KEYS:
            codes.append(NAMED_KEYS[part])
        elif len(part) == 1 and (part.isascii() and part.isalnum()):
            codes.append(ord(part.upper()))
        else:
            raise LaptopActionError(f"The shortcut key {part!r} isn't one we know.")
    if all(code in MODIFIERS for code in codes):
        raise LaptopActionError("A shortcut needs a key besides Ctrl, Shift, Alt or Win.")
    if len(set(codes)) != len(codes):
        raise LaptopActionError(f"{text!r} names the same key twice.")
    return codes


def check_website(url: str) -> None:
    if not url.startswith(("https://", "http://")):
        raise LaptopActionError("Websites must start with https://")


class OtherComputer:
    """Not Windows: websites open; the Windows-only steps say so plainly."""

    async def play_sound(self, file: str) -> None:
        raise LaptopActionError("Sound keys work on Windows only")

    async def media(self, key: str) -> None:
        raise LaptopActionError("Music keys work on Windows only")

    async def hotkey(self, keys: str) -> None:
        parse_keys(keys)
        raise LaptopActionError("Shortcut keys work on Windows only")

    async def open_app(self, path: str) -> None:
        raise LaptopActionError("App keys work on Windows only")

    async def open_website(self, url: str) -> None:
        check_website(url)
        if not webbrowser.open(url):
            raise LaptopActionError("No web browser opened")

    async def type_text(self, text: str) -> None:
        raise LaptopActionError("Text keys work on Windows only")

    async def lock(self) -> None:
        raise LaptopActionError("The lock key works on Windows only")

    async def mic_everywhere(self, change: str) -> bool | None:
        raise LaptopActionError("Muting the mic everywhere works on Windows only")

    async def focus_app(self, targets: tuple[str, ...]) -> bool:
        raise LaptopActionError("App keys work on Windows only")

    async def front_app(self) -> str:
        return ""  # decks switch by themselves on Windows only

    async def running_apps(self) -> list[str]:
        return []


def make_laptop() -> Laptop:
    if sys.platform == "win32":
        from project_control.system.win.laptop import WindowsLaptop

        return WindowsLaptop()
    return OtherComputer()
