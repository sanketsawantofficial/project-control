"""The public Docs section: website/docs/*.md becomes website/public/docs/*.html.

One short page per task, written for people using the app, about what works today.
Rendered with the markdown package when it's installed (Netlify installs it); without
it, each page still appears, as plain text.
"""

from __future__ import annotations

import html
import re
from pathlib import Path

HERE = Path(__file__).resolve().parent
SOURCE = HERE / "docs"

# (file stem, title in the sidebar, group), in reading order
PAGES = (
    ("index", "Docs home", "Start"),
    ("getting-started", "Getting started", "Start"),
    ("connect-phone", "Connect your phone", "Start"),
    ("the-deck", "Using the deck", "Use it"),
    ("decks", "Decks for every job", "Use it"),
    ("work", "Use it for work", "Use it"),
    ("edit-deck", "Change your deck", "Use it"),
    ("share-decks", "Share your decks", "Use it"),
    ("make-it-yours", "Make it yours", "Use it"),
    ("panic-undo", "Panic and Undo", "Use it"),
    ("before-live", "Before you go live", "Use it"),
    ("vertical", "Vertical streams", "Use it"),
    ("mic-guard", "Mic Guard", "Use it"),
    ("live-chat", "Live chat on your phone", "Use it"),
    ("sounds", "Sound board", "Use it"),
    ("obs-panel", "The panel inside OBS", "Use it"),
    ("android-app", "The Android app", "Use it"),
    ("settings", "Settings and quitting", "Use it"),
    ("check-connection", "When something doesn't work", "Help"),
    ("privacy", "Privacy", "Help"),
    ("coming-soon", "Coming soon", "Help"),
)


def to_html(text: str) -> str:
    try:
        import markdown
    except ImportError:
        return f"<pre>{html.escape(text)}</pre>"
    return markdown.markdown(text, extensions=["tables", "fenced_code", "sane_lists"])


def plain(markup: str) -> str:
    """Words only, for the search box."""
    return re.sub(r"\s+", " ", html.unescape(re.sub(r"<[^>]+>", " ", markup))).strip().lower()


def summary(markup: str, limit: int = 96) -> str:
    """The page's first sentence: what a docs card says the page is about."""
    words = ""
    for paragraph in re.findall(r"<p>(.*?)</p>", markup, re.S):  # the first with words
        words = re.sub(r"\s+", " ", html.unescape(re.sub(r"<[^>]+>", "", paragraph))).strip()
        if words:
            break
    sentence = re.split(r"(?<=[.!?:])\s", words.strip(), maxsplit=1)[0].rstrip(":")
    return sentence if len(sentence) <= limit else sentence[: limit - 1].rsplit(" ", 1)[0] + "…"


def build_docs(out: Path, values: dict[str, str]) -> list[Path]:
    """Write every docs page. `values` fills {{APP_NAME}} and friends."""
    folder = out / "docs"
    folder.mkdir(parents=True, exist_ok=True)
    rendered = {}
    for stem, _title, _group in PAGES:
        text = (SOURCE / f"{stem}.md").read_text(encoding="utf-8")
        for key, value in values.items():
            text = text.replace("{{" + key + "}}", value)
        rendered[stem] = to_html(text)

    nav = []
    group = ""
    for stem, title, page_group in PAGES:
        if page_group != group:
            group = page_group
            nav.append(f'<p class="docs-group">{html.escape(group)}</p>')
        words = html.escape(plain(rendered[stem])[:2000], quote=True)
        nav.append(
            f'<a href="{stem}.html" data-page="{stem}" data-text="{words}">{html.escape(title)}</a>'
        )
    nav_html = "\n".join(nav)

    name = html.escape(values.get("APP_NAME", ""))
    version = html.escape(values.get("VERSION", ""))
    written = []
    for position, (stem, title, _group) in enumerate(PAGES):
        body = rendered[stem]
        if stem == "index":
            cards = "".join(
                f'<a class="doc-card" href="{s}.html"><small>{html.escape(g)}</small>'
                f"<b>{html.escape(t)}</b><span>{html.escape(summary(rendered[s]))}</span></a>"
                for s, t, g in PAGES[1:]
            )
            body += f'<div class="doc-cards">{cards}</div>'
        before = PAGES[position - 1] if position > 0 else None
        after = PAGES[position + 1] if position + 1 < len(PAGES) else None
        pager = '<nav class="pager">'
        if before:
            pager += f'<a href="{before[0]}.html">← {html.escape(before[1])}</a>'
        if after:
            pager += f'<a class="next" href="{after[0]}.html">{html.escape(after[1])} →</a>'
        pager += "</nav>"
        page = f"""<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="theme-color" content="#0E0E0F">
<title>{html.escape(title)} · {name} Docs</title>
<link rel="icon" href="../logo.svg" type="image/svg+xml">
<link rel="manifest" href="../manifest.webmanifest">
<link rel="stylesheet" href="../design.css">
<link rel="stylesheet" href="../site.css">
</head>
<body class="docs-page">
<nav class="top">
  <div class="wrap top-row">
    <a class="brand" href="../index.html">
      <img src="../logo.svg" alt="" width="32" height="32"><span>{name}</span></a>
    <div class="top-links">
      <a class="keep" href="index.html">Docs</a>
      <a href="../guide.html">Install guide</a>
      <a class="top-cta" href="../index.html#download">Download</a>
    </div>
  </div>
</nav>
<div class="wrap docs-layout">
  <aside class="docs-nav">
    <input class="docs-search" id="docsSearch" type="search"
      placeholder="Search the docs…" aria-label="Search the docs">
    <details class="docs-menu" id="docsMenu" open>
      <summary>All docs pages</summary>
      <nav id="docsNav" aria-label="Docs pages">
{nav_html}
      </nav>
    </details>
  </aside>
  <main class="docs-body" data-current="{stem}">
{body}
{pager}
  </main>
</div>
<footer class="wrap foot">
  <div class="brand"><img src="../logo.svg" alt="" width="24" height="24">
    <span>{name} {version}</span></div>
  <p>Works with OBS Studio. Not made by or affiliated with the OBS Project.</p>
  <nav class="foot-links"><a href="../privacy.html">Privacy policy</a>
    <a href="../terms.html">Terms</a><a href="../licenses.html">Licences</a></nav>
</footer>
<script src="../site.js"></script>
</body>
</html>
"""
        target = folder / f"{stem}.html"
        target.write_text(page, encoding="utf-8")
        written.append(target)
    return written
