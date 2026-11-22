"""The website's legal pages: the privacy policy, the terms of use and the open-source
licences, written in plain words in website/legal/*.md.

The contact address comes from Netlify's CONTACT_EMAIL setting, never from the code. Until
it is set, the pages say one will be added; with it, the build also writes
/.well-known/security.txt so security researchers know where to write.
"""

from __future__ import annotations

import html
import re
from datetime import datetime, timedelta, timezone
from pathlib import Path

import docs_pages

HERE = Path(__file__).resolve().parent
SOURCE = HERE / "legal"
UPDATED = "22 November 2026"  # change with the words, never with each build
PAGES = (
    ("privacy", "Privacy policy"),
    ("terms", "Terms of use"),
    ("licenses", "Open-source licences"),
)
CURRENT = ' aria-current="page"'
EMAIL = re.compile(r"[A-Za-z0-9._%+-]{1,64}@[A-Za-z0-9.-]{1,190}\.[A-Za-z]{2,24}")


def contact_line(email: str) -> str:
    if email and EMAIL.fullmatch(email):
        safe = html.escape(email, quote=True)
        return f'Questions, requests or a security problem: <a href="mailto:{safe}">{safe}</a>.'
    return (
        "A contact email will be listed here before the public release. Until then, use the "
        "contact details on the download page."
    )


def build_legal(out: Path, name: str, version: str, email: str, footer_brand: str) -> None:
    contact = contact_line(email)
    links = "".join(f'<a href="{stem}.html">{html.escape(title)}</a>' for stem, title in PAGES)
    for stem, title in PAGES:
        nav = "".join(
            f'<a href="{other}.html"{CURRENT if other == stem else ""}>{html.escape(label)}</a>'
            for other, label in PAGES
        )
        text = (SOURCE / f"{stem}.md").read_text(encoding="utf-8")
        text = text.replace("{{APP_NAME}}", name).replace("{{UPDATED}}", UPDATED)
        body = docs_pages.to_html(text).replace("{{CONTACT}}", contact)
        page = f"""<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover">
<meta name="theme-color" content="#0E0E0F">
<title>{html.escape(title)} · {html.escape(name)}</title>
<link rel="icon" href="logo.svg" type="image/svg+xml">
<link rel="manifest" href="manifest.webmanifest">
<link rel="stylesheet" href="design.css">
<link rel="stylesheet" href="site.css">
</head>
<body class="legal-page">
<nav class="top">
  <div class="wrap top-row">
    <a class="brand" href="index.html"><img src="logo.svg" alt="" width="32" height="32"
      ><span>{html.escape(name)}</span></a>
    <div class="top-links">
      <a class="keep" href="docs/index.html">Docs</a>
      <a class="top-cta" href="index.html#download">Download</a>
    </div>
  </div>
</nav>
<main class="wrap legal">
  <nav class="legal-nav" aria-label="Legal pages">{nav}</nav>
  <article class="docs-body legal-body" data-current="{stem}">
{body}
  </article>
</main>
<footer class="wrap foot">
  <div class="brand">{footer_brand}</div>
  <nav class="foot-links"><a href="index.html">Home</a>{links}</nav>
</footer>
<script src="site.js"></script>
</body>
</html>
"""
        (out / f"{stem}.html").write_text(page, encoding="utf-8")
    if email and EMAIL.fullmatch(email):
        expires = (datetime.now(timezone.utc) + timedelta(days=365)).strftime(  # noqa: UP017
            "%Y-%m-%dT00:00:00Z"
        )
        folder = out / ".well-known"
        folder.mkdir(exist_ok=True)
        (folder / "security.txt").write_text(
            f"Contact: mailto:{email}\nExpires: {expires}\nPreferred-Languages: en\n"
            "Policy: /privacy.html\n",
            encoding="utf-8",
        )
