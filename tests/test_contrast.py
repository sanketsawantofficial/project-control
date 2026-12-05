"""The contrast test (build guide, section 10): the PC's and the phone's Midnight colours.

Words need 4.5 to 1 against every surface they sit on; icons, edges and status fills need
3 to 1. The other looks and accents, and the contrast levels, are checked in Rust
(pc/app/tests/looks.rs); this reads the colour files the apps are built from, so a colour
changed by hand in either app is caught too.
"""

import re
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parent.parent
THEME = ROOT / "pc" / "app" / "ui" / "theme.slint"
MIDNIGHT = ROOT / "phone" / "shared" / "src" / "commonMain" / "kotlin" / "dev"
MIDNIGHT = MIDNIGHT / "projectcontrol" / "deck" / "ui" / "Midnight.kt"


def luminance(rgb: str) -> float:
    def channel(c: int) -> float:
        c = c / 255
        return c / 12.92 if c <= 0.03928 else ((c + 0.055) / 1.055) ** 2.4

    r, g, b = (int(rgb[i : i + 2], 16) for i in (0, 2, 4))
    return 0.2126 * channel(r) + 0.7152 * channel(g) + 0.0722 * channel(b)


def contrast(a: str, b: str) -> float:
    la, lb = sorted((luminance(a), luminance(b)), reverse=True)
    return (la + 0.05) / (lb + 0.05)


COLOUR = re.compile(r"property <color> ([\w-]+): #([0-9A-Fa-f]{6})([0-9A-Fa-f]{2})?;")


def pc_colours() -> dict[str, str]:
    # A colour with see-through (8 digits) is a tint, never a surface or words: left out
    found = COLOUR.findall(THEME.read_text())
    return {name: value.upper() for name, value, alpha in found if not alpha}


def phone_colours() -> dict[str, str]:
    found = re.findall(r"val (\w+) = Color\(0xFF([0-9A-Fa-f]{6})\)", MIDNIGHT.read_text())
    return {name: value.upper() for name, value in found}


PC = pc_colours()
PHONE = phone_colours()

PC_SURFACES = ["bg", "surface-1", "surface-2", "surface-3", "sunken", "card-top", "card-bottom",
               "card-raised-top", "card-raised-bottom", "sidebar-top", "sidebar-bottom",
               "button-top", "button-bottom", "nav-on-top", "nav-on-bottom"]  # fmt: skip
PC_WORDS = ["text", "text-2", "text-3", "link", "live-text", "ok-text", "warn-text", "safety"]
PC_MARKS = ["live", "ok", "warn", "focus", "accent-hi"]
# A switch's outline and a drop box's edge sit on these
PC_EDGE_SURFACES = ["bg", "surface-1", "surface-2", "card-top", "card-bottom", "card-raised-top"]

PHONE_SURFACES = ["bg", "surface1", "surface2", "surface3"]
PHONE_WORDS = ["text", "text2", "text3", "link", "liveText", "okText"]
PHONE_MARKS = ["live", "ok"]


def test_the_files_were_read():
    assert len(PC) > 30, PC
    assert {"bg", "text", "accent"} <= PHONE.keys(), PHONE


@pytest.mark.parametrize("words", PC_WORDS)
def test_pc_words_read_on_every_surface(words):
    for surface in PC_SURFACES:
        ratio = contrast(PC[words], PC[surface])
        assert ratio >= 4.5, f"{words} on {surface}: {ratio:.2f} to 1"


@pytest.mark.parametrize("mark", PC_MARKS)
def test_pc_icons_and_edges_show_on_every_surface(mark):
    for surface in PC_SURFACES:
        ratio = contrast(PC[mark], PC[surface])
        assert ratio >= 3, f"{mark} on {surface}: {ratio:.2f} to 1"


def test_pc_strong_edges_show_on_cards():
    for surface in PC_EDGE_SURFACES:
        ratio = contrast(PC["line-strong"], PC[surface])
        assert ratio >= 3, f"line-strong on {surface}: {ratio:.2f} to 1"


def test_pc_white_words_read_on_buttons():
    for fill in ["accent", "accent-lo", "primary-top", "primary-bottom", "primary-hover-top",
                 "primary-hover-bottom"]:  # fmt: skip
        ratio = contrast("FFFFFF", PC[fill])
        assert ratio >= 4.5, f"white on {fill}: {ratio:.2f} to 1"


@pytest.mark.parametrize("words", PHONE_WORDS)
def test_phone_words_read_on_every_surface(words):
    for surface in PHONE_SURFACES:
        ratio = contrast(PHONE[words], PHONE[surface])
        assert ratio >= 4.5, f"{words} on {surface}: {ratio:.2f} to 1"


@pytest.mark.parametrize("mark", PHONE_MARKS)
def test_phone_status_colours_show_on_every_surface(mark):
    for surface in PHONE_SURFACES:
        ratio = contrast(PHONE[mark], PHONE[surface])
        assert ratio >= 3, f"{mark} on {surface}: {ratio:.2f} to 1"


def test_phone_white_words_read_on_the_accent():
    assert contrast("FFFFFF", PHONE["accent"]) >= 4.5


def test_the_phone_and_the_pc_use_the_same_midnight():
    same = {"bg": "bg", "surface1": "surface-1", "surface2": "surface-2", "surface3": "surface-3",
            "line2": "line-2", "live": "live", "liveText": "live-text", "ok": "ok",
            "okText": "ok-text", "text": "text", "text2": "text-2", "text3": "text-3",
            "accent": "accent", "link": "link"}  # fmt: skip
    for phone, pc in same.items():
        assert PHONE[phone] == PC[pc], f"phone {phone} {PHONE[phone]}, PC {pc} {PC[pc]}"
