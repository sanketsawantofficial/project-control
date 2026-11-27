"""The colours in design.css stay readable in every theme (docs/design/build-guide.md, 3).

Reads the tokens straight from the file: the default (Midnight) on `:root, body`, and each
theme's own block on top of it. Contrast is the WCAG 2.2 formula; text needs 4.5 to 1.
"""

import re
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parent.parent
CSS = ROOT / "project_control" / "ui"
DESIGN = CSS / "phone" / "design.css"

BLOCK = re.compile(r"([^{}]+)\{([^{}]*)\}")
TOKEN = re.compile(r"(--[\w-]+)\s*:\s*([^;]+);")
HEX = re.compile(r"#[0-9A-Fa-f]{6}")

THEMES = ["default", "graphite", "light", "midnight", "forest", "sunset", "coast"]

# (words, behind them): every pair must reach 4.5 to 1
TEXT_PAIRS = [
    ("--text", "--bg"),
    ("--text", "--surface-1"),
    ("--text", "--surface-2"),
    ("--text-2", "--bg"),
    ("--text-2", "--surface-1"),
    ("--text-2", "--surface-2"),
    ("--text-3", "--bg"),
    ("--text-3", "--surface-1"),
    ("--link", "--bg"),
    ("--link", "--surface-1"),
    ("--accent-text", "--accent"),
    ("--danger-text", "--bg"),
    ("--live-text", "--bg"),
    ("--ok-text", "--bg"),
    ("--warn-text", "--bg"),
]


def _strip_comments(css: str) -> str:
    return re.sub(r"/\*.*?\*/", "", css, flags=re.DOTALL)


def _tokens(theme: str) -> dict[str, str]:
    """The tokens a page sees in one theme: the defaults, then that theme's blocks."""
    found: dict[str, str] = {}
    for selector, body in BLOCK.findall(_strip_comments(DESIGN.read_text(encoding="utf-8"))):
        names = [part.strip() for part in selector.split(",")]
        mine = ":root" in names if theme == "default" else f"body.theme-{theme}" in names
        if mine:
            found.update({name: value.strip() for name, value in TOKEN.findall(body)})
    return found


def _resolve(tokens: dict[str, str], name: str, depth: int = 0) -> str | None:
    """A token's colour as #RRGGBB, following var(--other); None for anything else."""
    value = tokens.get(name)
    if value is None or depth > 8:
        return None
    ref = re.fullmatch(r"var\((--[\w-]+)\)", value)
    if ref:
        return _resolve(tokens, ref.group(1), depth + 1)
    return value if HEX.fullmatch(value) else None


def _luminance(colour: str) -> float:
    channels = [int(colour[i : i + 2], 16) / 255 for i in (1, 3, 5)]
    linear = [c / 12.92 if c <= 0.03928 else ((c + 0.055) / 1.055) ** 2.4 for c in channels]
    return 0.2126 * linear[0] + 0.7152 * linear[1] + 0.0722 * linear[2]


def contrast(a: str, b: str) -> float:
    high, low = sorted((_luminance(a), _luminance(b)), reverse=True)
    return (high + 0.05) / (low + 0.05)


def test_the_formula():
    assert round(contrast("#FFFFFF", "#000000"), 1) == 21.0
    assert round(contrast("#FFFFFF", "#6B4EF6"), 1) == 5.2


@pytest.mark.parametrize("theme", THEMES)
def test_words_are_readable_in_every_theme(theme: str):
    tokens = {**_tokens("default"), **(_tokens(theme) if theme != "default" else {})}
    checked = 0
    for words, behind in TEXT_PAIRS:
        fg, bg = _resolve(tokens, words), _resolve(tokens, behind)
        if fg and bg:
            ratio = contrast(fg, bg)
            assert ratio >= 4.5, f"{theme}: {words} {fg} on {behind} {bg} is {ratio:.2f} to 1"
            checked += 1
    assert checked >= 10, f"{theme}: too few colour pairs could be read"


def test_midnight_key_edges_stay_visible():
    tokens = _tokens("default")
    edge, bg = _resolve(tokens, "--line-strong"), _resolve(tokens, "--bg")
    assert edge and bg and contrast(edge, bg) >= 3


def test_every_colour_name_used_is_defined():
    """A misspelt var(--name) silently draws nothing; catch it here."""
    files = [DESIGN, CSS / "phone" / "app.css", CSS / "desktop" / "desktop.css"]
    texts = [_strip_comments(f.read_text(encoding="utf-8")) for f in files]
    defined = {name for text in texts for name, _ in TOKEN.findall(text)}
    for path, text in zip(files, texts, strict=True):
        for name in sorted(set(re.findall(r"var\((--[\w-]+)", text))):
            assert name in defined, f"{path.name} uses {name}, which nothing defines"
