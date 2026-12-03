"""The owner area of the website: plans, wireframes, screens and branding, encrypted.

Built with Netlify's OWNER_PASSPHRASE, or "mango" until one is set (build.py).
Everything inside is encrypted
with AES-256-GCM, using a key made from the passphrase with PBKDF2-SHA256, so the files
on the website are unreadable without it; the browser decrypts them after the owner
types the passphrase. The address is unlisted, search engines are asked to stay away,
and the only way in is the footer logo, which looks like any other logo.

Needs two build-time packages, installed by netlify.toml: markdown (BSD) and
cryptography (Apache-2.0 or BSD). Without them, or without the passphrase, the area is
simply not built and the footer logo links nowhere.
"""

from __future__ import annotations

import base64
import hashlib
import html
import json
import os
import re
import shutil
from datetime import datetime, timezone
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
DOCS = ROOT / "docs"
OWNER = HERE / "owner"
ITERATIONS = 400_000  # PBKDF2 rounds: slow enough to make guessing costly, quick to open

# (page id, title, group, source). Markdown files come from docs/; "fragment" pages are
# hand-made HTML in website/owner/.
PAGES = (
    ("dashboard", "Dashboard", "Overview", "generated"),
    ("status", "Where we are", "Plan", "status.md"),
    ("feature-map", "Feature map", "Plan", "feature-map.md"),
    ("modules", "Modules", "Plan", "modules.md"),
    ("product", "Product", "Plan", "product.md"),
    ("roadmap", "Roadmap", "Plan", "roadmap.md"),
    ("decisions", "Decisions", "Plan", "decisions.md"),
    ("rebuild", "The rebuild", "Plan", "rebuild.md"),
    ("wireframes", "Wireframes", "Design", "fragment"),
    ("wireframes-text", "Wireframes (text)", "Design", "design/wireframes.md"),
    ("screens", "Screens", "Design", "generated"),
    ("branding", "Branding", "Design", "fragment"),
    ("brand", "Brand rules", "Design", "brand.md"),
    ("rebuild-architecture", "New apps: how they work", "Build", "rebuild-architecture.md"),
    ("architecture", "Architecture", "Build", "architecture.md"),
    ("code-structure", "Code structure", "Build", "code-structure.md"),
    ("handoff", "Handoff", "Build", "HANDOFF.md"),
    ("try-the-app", "Try the app", "Build", "try-the-app.md"),
    ("website", "Website setup", "Build", "website.md"),
    ("business", "Business", "Later", "business.md"),
    ("legal", "Legal checklist", "Later", "legal-checklist.md"),
)
_DOC_IDS = {source: page_id for page_id, _, _, source in PAGES if source.endswith(".md")}


def available() -> bool:
    try:
        import markdown  # noqa: F401
        from cryptography.hazmat.primitives.ciphers.aead import AESGCM  # noqa: F401
    except ImportError:
        return False
    return True


def area_slug(passphrase: str) -> str:
    """The unlisted folder name: stable for a passphrase, unguessable without it."""
    return hashlib.sha256(f"owner-area|{passphrase}".encode()).hexdigest()[:20]


def render_markdown(path: Path) -> str:
    import markdown

    text = path.read_text(encoding="utf-8")
    page = markdown.markdown(text, extensions=["tables", "fenced_code", "sane_lists"])

    # Links between docs become links between pages of the owner area.
    def relink(match: re.Match[str]) -> str:
        target = match.group(1)
        name = os.path.normpath(os.path.join(path.parent.relative_to(DOCS).as_posix(), target))
        name = name.replace("\\", "/").lstrip("./")
        page_id = _DOC_IDS.get(name)
        return f'href="#{page_id}"' if page_id else 'href="#" class="dead-link"'

    page = re.sub(r'href="([^":#]+\.md)(?:#[^"]*)?"', relink, page)
    # Links outside docs/ (code files, folders) aren't pages here: keep their text only.
    page = re.sub(r'href="(\.\./[^"]*)"', 'href="#" class="dead-link"', page)
    return page


def _image(path: Path) -> str:
    kind = "image/png" if path.suffix == ".png" else "image/jpeg"
    return f"data:{kind};base64,{base64.b64encode(path.read_bytes()).decode()}"


# The new PC app's pictures (docs/design/pc/, made by scripts/pc_shots.py), in order
NEW_PC_SHOTS = [
    ("home-check", "New PC app: Home, off air, the check finds two things"),
    ("home-go-live", "New PC app: Go live with things to check"),
    ("home-live", "New PC app: Home while live, figures from OBS"),
    ("home-no-obs", "New PC app: OBS is closed"),
    ("home-small", "New PC app: a small window"),
    ("deck", "New PC app: the Deck, keys lit by OBS"),
    ("deck-edit", "New PC app: editing a key"),
    ("deck-library", "New PC app: picking what a key does"),
    ("phones-pair", "New PC app: adding a phone with the QR code"),
    ("phones-question", "New PC app: pairing by matching numbers"),
    ("phones-two", "New PC app: two paired phones"),
    ("settings", "New PC app: Settings"),
    ("settings-all", "New PC app: every Settings section, the mic's level live"),
    ("sounds", "New PC app: the sound board"),
    ("about", "New PC app: About"),
    ("first-run", "New PC app: the first run's welcome"),
]


def screens_page() -> str:
    """Real screens from the app (shared with the public site) and the old design canvas."""
    shots = [
        ("img/deck.jpg", "Phone: the deck while live"),
        ("img/panic.jpg", "Phone: after Panic"),
        ("img/mic-guard.jpg", "Phone: Mic Guard alert"),
        ("img/app-home.jpg", "Laptop app: Home"),
        ("img/app-phones.jpg", "Laptop app: Phones"),
        ("img/app-deck.jpg", "Laptop app: Deck editor"),
        ("img/app-micguard.jpg", "Laptop app: Mic Guard"),
        ("img/chat.jpg", "Phone: live chat"),
        ("img/list.jpg", "Phone: keys as a list"),
        ("img/app-bar.jpg", "Laptop app: the phone's bottom bar"),
        ("img/app-settings.jpg", "Laptop app: Settings"),
        ("img/dock.jpg", "Inside OBS: the panel"),
    ]
    now = "".join(
        f'<figure class="shot"><img src="../../{src}" alt="" loading="lazy">'
        f"<figcaption>{html.escape(caption)}</figcaption></figure>"
        for src, caption in shots
    )
    old = "".join(
        f'<figure class="shot old"><img src="{_image(png)}" alt="" loading="lazy">'
        f"<figcaption>{html.escape(png.stem)}</figcaption></figure>"
        for png in sorted((DOCS / "design").glob("*.png"))
    )
    new_pc = "".join(
        f'<figure class="shot"><img src="{_image(DOCS / "design" / "pc" / f"{name}.jpg")}" '
        f'alt="" loading="lazy"><figcaption>{html.escape(caption)}</figcaption></figure>'
        for name, caption in NEW_PC_SHOTS
        if (DOCS / "design" / "pc" / f"{name}.jpg").is_file()
    )
    return (
        "<h1>Screens</h1><p>The app as it is now, taken from the real code by "
        "<code>website/screenshots.py</code>.</p>"
        f'<div class="shots">{now}</div>'
        + (
            "<h2>The new PC app, as built so far</h2><p>The rebuild in Rust, drawn by "
            "the app itself against a stand-in OBS and phone "
            "(<code>scripts/pc_shots.py</code>). Not on the download page yet.</p>"
            f'<div class="shots">{new_pc}</div>'
            if new_pc
            else ""
        )
        + (
            "<h2>The first design canvas</h2><p>From before the plan review: kept for "
            'reference; <a href="#wireframes">Wireframes</a> shows where the screens are '
            f'going.</p><div class="shots">{old}</div>'
            if old
            else ""
        )
    )


def dashboard_page(build_line: str) -> str:
    modules = render_markdown(DOCS / "modules.md")
    table = re.search(r"<table>.*?</table>", modules, re.S)
    return (
        "<h1>Dashboard</h1>"
        f'<p class="lead">{html.escape(build_line)}. Everything here is private: it is '
        "encrypted on the website and opens only with your passphrase.</p>"
        '<div class="cards">'
        '<a class="card" href="#feature-map"><b>Feature map</b><span>What the app will do, '
        "for streaming, work and every day</span></a>"
        '<a class="card" href="#wireframes"><b>Wireframes</b><span>Where each screen is '
        "going</span></a>"
        '<a class="card" href="#screens"><b>Screens</b><span>The app as it is now</span></a>'
        '<a class="card" href="#branding"><b>Branding</b><span>Logo, colours, type, '
        "words</span></a>"
        '<a class="card" href="#decisions"><b>Decisions</b><span>What we decided and '
        "why</span></a>"
        '<a class="card" href="#handoff"><b>Handoff</b><span>Every request and what was '
        "done</span></a>"
        "</div>"
        "<h2>Modules</h2>" + (table.group(0) if table else "")
    )


def collect(build_line: str, app_name: str = "") -> dict:
    pages = []
    for page_id, title, group, source in PAGES:
        if source == "generated":
            body = dashboard_page(build_line) if page_id == "dashboard" else screens_page()
        elif source == "fragment":
            body = (OWNER / f"{page_id}.html").read_text(encoding="utf-8")
            body = body.replace("{{APP_NAME}}", html.escape(app_name))
        else:
            body = render_markdown(DOCS / source)
        pages.append({"id": page_id, "title": title, "group": group, "html": body})
    built = datetime.now(timezone.utc).strftime("%Y-%m-%d %H:%M UTC")  # noqa: UP017 (any Python)
    return {"built": built, "pages": pages}


def encrypt(passphrase: str, payload: dict) -> dict:
    from cryptography.hazmat.primitives.ciphers.aead import AESGCM

    salt = os.urandom(16)
    nonce = os.urandom(12)
    key = hashlib.pbkdf2_hmac("sha256", passphrase.encode(), salt, ITERATIONS, 32)
    data = AESGCM(key).encrypt(nonce, json.dumps(payload).encode(), None)
    return {
        "v": 1,
        "kdf": "PBKDF2-SHA256",
        "iterations": ITERATIONS,
        "salt": base64.b64encode(salt).decode(),
        "nonce": base64.b64encode(nonce).decode(),
        "data": base64.b64encode(data).decode(),
    }


def decrypt(passphrase: str, sealed: dict) -> dict:
    """The same steps the browser takes; used by the tests."""
    from cryptography.hazmat.primitives.ciphers.aead import AESGCM

    salt = base64.b64decode(sealed["salt"])
    key = hashlib.pbkdf2_hmac("sha256", passphrase.encode(), salt, sealed["iterations"], 32)
    nonce, data = base64.b64decode(sealed["nonce"]), base64.b64decode(sealed["data"])
    plain = AESGCM(key).decrypt(nonce, data, None)
    return json.loads(plain)


def build_area(out: Path, passphrase: str, app_name: str, build_line: str) -> str:
    """Write out/s/<slug>/ and return the footer link's address, or "" if not built."""
    if not passphrase or not available():
        return ""
    slug = area_slug(passphrase)
    folder = out / "s" / slug
    folder.mkdir(parents=True)
    sealed = encrypt(passphrase, collect(build_line, app_name))
    (folder / "vault.json").write_text(json.dumps(sealed), encoding="utf-8")
    shell = (OWNER / "shell.html").read_text(encoding="utf-8")
    (folder / "index.html").write_text(
        shell.replace("{{APP_NAME}}", html.escape(app_name)), encoding="utf-8"
    )
    for name in ("vault.js", "vault.css"):
        shutil.copy2(OWNER / name, folder / name)
    print("Built the owner area (encrypted).")
    return f"s/{slug}/"
