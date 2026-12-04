"""The apps (docs/rebuild.md) agree with each other.

The PC app (Rust, pc/), the phone app (Kotlin, phone/) and the website (Astro, site/)
can't import Python, so the facts they share are checked here: the signing examples
they test against, the Midnight colours, and a licence row for every package.
"""

import base64
import hashlib
import hmac
import importlib.util
import json
import re
import tomllib
from pathlib import Path

import pytest


def sign(secret: str, text: str) -> str:
    """The signature the phone puts on a message's text: HMAC-SHA256, base64url unpadded."""
    key = base64.urlsafe_b64decode(secret + "=" * (-len(secret) % 4))
    digest = hmac.new(key, text.encode("utf-8"), hashlib.sha256).digest()
    return base64.urlsafe_b64encode(digest).rstrip(b"=").decode("ascii")


ROOT = Path(__file__).resolve().parent.parent
VECTORS = json.loads((ROOT / "tests" / "vectors" / "signing.json").read_text(encoding="utf-8"))
CASES = VECTORS["cases"]
CSS_COLOUR = re.compile(r"--([\w-]+):\s*(#[0-9A-Fa-f]{6});")
# A see-through colour: rgba(107, 78, 246, .18) is #6B4EF62E
CSS_RGBA = re.compile(r"--([\w-]+):\s*rgba\((\d+),\s*(\d+),\s*(\d+),\s*([\d.]+)\);")


@pytest.mark.parametrize("case", CASES, ids=[f"case-{i}" for i in range(len(CASES))])
def test_every_signing_example_is_what_python_makes(case: dict):
    assert sign(case["secret"], case["text"]) == case["sig"]


def test_the_examples_cover_the_hard_cases():
    texts = [case["text"] for case in CASES]
    assert "" in texts
    assert any(not text.isascii() for text in texts)  # signed as UTF-8, not UTF-16
    assert len({case["secret"] for case in CASES}) >= 3


def _midnight() -> dict[str, str]:
    """The Midnight colours as design.css has them: the first :root block."""
    css = (ROOT / "site" / "public" / "design.css").read_text(encoding="utf-8")
    start = css.index(":root")
    block = css[start : css.index("}", start)]
    colours = {name: value.upper() for name, value in CSS_COLOUR.findall(block)}
    for name, red, green, blue, alpha in CSS_RGBA.findall(block):
        parts = (int(red), int(green), int(blue), round(float(alpha) * 255))
        colours[name] = "#" + "".join(f"{part:02X}" for part in parts)
    return colours


def _kebab(name: str) -> str:
    """Kotlin's surface1 and lineStrong are design.css's surface-1 and line-strong."""
    return re.sub(r"(?<=[a-z])(?=[0-9A-Z])", "-", name).lower()


def _slint() -> dict[str, str]:
    text = (ROOT / "pc" / "app" / "ui" / "theme.slint").read_text(encoding="utf-8")
    return {
        name: value.upper()
        for name, value in re.findall(
            r"property <color> ([\w-]+): (#[0-9A-Fa-f]{6}(?:[0-9A-Fa-f]{2})?);", text
        )
    }


def _kotlin() -> dict[str, str]:
    path = ROOT / "phone/shared/src/commonMain/kotlin/dev/projectcontrol/deck/ui/Midnight.kt"
    text = path.read_text(encoding="utf-8")
    return {
        _kebab(name): f"#{value.upper()}"
        for name, value in re.findall(r"val (\w+) = Color\(0xFF([0-9A-Fa-f]{6})\)", text)
    }


def _site() -> dict[str, str]:
    text = (ROOT / "site" / "src" / "styles" / "midnight.css").read_text(encoding="utf-8")
    return {name: value.upper() for name, value in CSS_COLOUR.findall(text)}


@pytest.mark.parametrize("app", [_slint, _kotlin, _site], ids=["pc", "phone", "site"])
def test_every_app_has_the_midnight_colours_of_design_css(app):
    colours = app()
    assert {"bg", "text", "text-2", "accent"} <= colours.keys()
    midnight = _midnight()
    for name, value in colours.items():
        if re.search(r"-(top|bottom)$", name) and name not in midnight:
            continue  # the two ends of a soft fall (card-top), set by the PC's looks
        assert name in midnight, f"{name} is not a Midnight colour in design.css"
        assert value == midnight[name], f"{name} is {value}, design.css says {midnight[name]}"


def _packages() -> set[str]:
    """Every package the apps name: Rust crates, phone libraries, website packages."""
    names: set[str] = set()
    for cargo in sorted((ROOT / "pc").glob("*/Cargo.toml")):
        crate = tomllib.loads(cargo.read_text(encoding="utf-8"))
        for table in ("dependencies", "dev-dependencies", "build-dependencies"):
            names |= {name for name in crate.get(table, {}) if not name.startswith("deck-")}
    catalog = (ROOT / "phone" / "gradle" / "libs.versions.toml").read_text(encoding="utf-8")
    names |= {library["module"] for library in tomllib.loads(catalog)["libraries"].values()}
    site = json.loads((ROOT / "site" / "package.json").read_text(encoding="utf-8"))
    names |= {*site.get("dependencies", {}), *site.get("devDependencies", {})}
    return names


def test_every_package_of_the_new_apps_has_a_licence_row():
    checklist = (ROOT / "docs" / "legal-checklist.md").read_text(encoding="utf-8")
    section = checklist[checklist.index("## Third-party licences") :]
    section = section[: section.index("Not allowed without")]
    rows = {line.split("|")[1].strip() for line in section.splitlines() if line.startswith("| ")}
    packages = _packages()
    assert {"slint", "astro", "androidx.activity:activity-compose"} <= packages
    for package in sorted(packages):
        assert package in rows, (
            f"{package} is used by an app but has no row in docs/legal-checklist.md. "
            "Check its licence, and what it brings with it, first."
        )


def test_the_link_examples_are_what_the_spec_says():
    """tests/vectors/pairing.json is worked out from the spec by Python's own hashlib, so
    the Rust and Kotlin apps are checked against an implementation that isn't theirs."""
    spec = importlib.util.spec_from_file_location(
        "link_vectors", ROOT / "scripts" / "link_vectors.py"
    )
    vectors = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(vectors)
    assert vectors.VECTORS.read_text(encoding="utf-8") == vectors.text(), (
        "run: python scripts/link_vectors.py"
    )
    codes = [case["code"] for case in vectors.vectors()["pairing"]]
    assert all(len(code) == 6 and code.isdigit() for code in codes)
    assert len(set(codes)) == len(codes)


def _icons(text: str) -> list[tuple[str, str]]:
    return re.findall(r'"([A-Za-z]+)"(?:,| to) "([^"]+)"', text)


def test_the_phone_and_pc_have_the_same_icons_and_key_colours():
    pc = (ROOT / "pc" / "app" / "src" / "icons.rs").read_text(encoding="utf-8")
    phone = ROOT / "phone" / "shared" / "src" / "commonMain" / "kotlin" / "dev" / "projectcontrol"
    kotlin = (phone / "deck" / "ui" / "Icons.kt").read_text(encoding="utf-8")
    assert _icons(pc) and _icons(pc) == _icons(kotlin.split("fun iconPath")[0])
    words = (ROOT / "pc" / "app" / "src" / "words.rs").read_text(encoding="utf-8")
    rust = {
        name: "".join(f"{int(part, 16):02X}" for part in parts)
        for name, *parts in re.findall(r'"(\w+)" => \(0x(\w\w), 0x(\w\w), 0x(\w\w)\)', words)
    }
    phone_colours = dict(re.findall(r'"(\w+)" -> Color\(0xFF(\w{6})\)', kotlin))
    assert rust and rust == phone_colours
