"""Build the download website into website/public/. Netlify runs this (netlify.toml).

    python3 website/build.py

The name and version come from project_control/__init__.py, never typed here.

Downloads come from the GitHub release "test-build":
- With GITHUB_TOKEN set (a read-only token; the repository is private), the files are
  fetched and served by the website itself, under /downloads/.
- Without it, the buttons link to the GitHub release, which works only once the
  repository is public.

Plain Python 3.8+, no packages, so it runs on Netlify's build image as is.
"""

from __future__ import annotations

import html
import json
import os
import re
import shutil
import subprocess
import sys
import time
import urllib.error
import urllib.request
from datetime import datetime
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import docs_pages  # noqa: E402  (website/docs_pages.py: the public Docs)
import legal  # noqa: E402  (website/legal.py: privacy, terms, licences)
import vault  # noqa: E402  (website/vault.py: the owner area)

ROOT = HERE.parent
SOURCE = HERE / "src"
DESIGN_CSS = HERE.parent / "project_control" / "ui" / "phone" / "design.css"  # shared with the app
RELEASE_TAG = "test-build"
POLL_SECONDS = 20


def app_info() -> tuple[str, str]:
    text = (ROOT / "project_control" / "__init__.py").read_text(encoding="utf-8")
    name = re.search(r'^APP_NAME = "([^"]+)"', text, re.M)
    version = re.search(r'^__version__ = "([^"]+)"', text, re.M)
    if not name or not version:
        raise SystemExit("APP_NAME or __version__ is missing from project_control/__init__.py")
    return name.group(1), version.group(1)


def slug(name: str) -> str:
    return re.sub(r"[^A-Za-z0-9]+", "-", name).strip("-")


def file_names(name: str, version: str) -> dict[str, str]:
    """The release's file names, as .github/workflows/builds.yml makes them."""
    base = slug(name)
    return {
        "setup": f"{base}-setup-{version}.exe",
        "zip": f"{base}-windows-{version}.zip",
        "apk": f"{base}-android-{version}.apk",
    }


def repository() -> str:
    """owner/name: from GITHUB_REPOSITORY, Netlify's REPOSITORY_URL, or the git remote."""
    found = os.environ.get("GITHUB_REPOSITORY", "")
    if not found:
        url = os.environ.get("REPOSITORY_URL", "")
        if not url:
            try:
                url = subprocess.run(
                    ["git", "remote", "get-url", "origin"],
                    cwd=ROOT,
                    capture_output=True,
                    text=True,
                    check=False,
                ).stdout
            except OSError:
                url = ""
        match = re.search(r"github\.com[/:]([^/]+/[^/\s]+?)(?:\.git)?\s*$", url.strip())
        found = match.group(1) if match else ""
    if not found:
        raise SystemExit("Can't tell which GitHub repository to download from.")
    return found


class _NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, *args, **kwargs):  # type: ignore[no-untyped-def]
        return None


def _get(url: str, headers: dict[str, str]) -> tuple[int, dict[str, str], bytes]:
    request = urllib.request.Request(url, headers=headers)
    opener = urllib.request.build_opener(_NoRedirect)
    try:
        with opener.open(request, timeout=120) as response:
            return response.status, dict(response.headers), response.read()
    except urllib.error.HTTPError as error:
        return error.code, dict(error.headers), error.read()


def _api(token: str) -> dict[str, str]:
    return {
        "Authorization": f"Bearer {token}",
        "Accept": "application/vnd.github+json",
        "User-Agent": "website-build",
    }


def get_release(repo: str, token: str, api: str, missing_ok: bool = False) -> dict | None:
    status, _, body = _get(f"{api}/repos/{repo}/releases/tags/{RELEASE_TAG}", _api(token))
    if status == 404 and missing_ok:
        return None  # GitHub is replacing it, or it is still a draft
    if status != 200:
        raise SystemExit(
            f"GitHub said {status} for the release. Check GITHUB_TOKEN can read {repo}."
        )
    return json.loads(body)


def wait_for_release(repo: str, token: str, api: str, commit: str, seconds: float) -> dict:
    """Netlify starts as soon as a change reaches main; GitHub needs a few minutes to make
    that change's downloads. Wait for them, so the site never serves older files. While
    GitHub swaps the old release for the new one, the release is missing for a moment:
    that is waited out too, never a failed website."""
    deadline = time.monotonic() + seconds
    release = get_release(repo, token, api, missing_ok=True)
    while release is None or (commit and release.get("target_commitish") != commit):
        if time.monotonic() > deadline:
            if release is None:
                raise SystemExit("GitHub has no published test build. Did the last build finish?")
            print("The release for this change isn't ready; using the newest one there is.")
            return release
        print("Waiting for GitHub to finish this change's downloads…")
        time.sleep(POLL_SECONDS)
        release = get_release(repo, token, api, missing_ok=True)
    return release


def download_asset(asset: dict, token: str) -> bytes:
    headers = {**_api(token), "Accept": "application/octet-stream"}
    status, response_headers, data = _get(asset["url"], headers)
    if status in (301, 302, 303, 307, 308):
        # The file itself lives elsewhere; that server must not get our token.
        location = response_headers.get("Location") or response_headers.get("location")
        status, _, data = _get(location, {"User-Agent": "website-build"})
    if status != 200:
        raise SystemExit(f"Couldn't download {asset['name']}: {status}")
    return data


def fetch_release(release: dict, token: str, out: Path, wanted: dict[str, str]) -> dict:
    """Download the wanted files from the release into out/downloads. Returns their details."""
    assets = {asset["name"]: asset for asset in release.get("assets", [])}
    folder = out / "downloads"
    folder.mkdir(parents=True, exist_ok=True)
    found = {}
    for kind, name in wanted.items():
        asset = assets.get(name)
        if asset is None:
            raise SystemExit(f"The release has no {name}. Did the last build finish?")
        data = download_asset(asset, token)
        (folder / name).write_bytes(data)
        found[kind] = {"url": f"downloads/{name}", "size": len(data)}
        print(f"Fetched {name} ({human_size(len(data))})")
    info = {}
    if "build-info.json" in assets:
        try:
            info = json.loads(download_asset(assets["build-info.json"], token))
        except (SystemExit, ValueError):
            info = {}
    return {"files": found, "published": release.get("published_at", ""), "build": info}


def recent_changes(repo: str, token: str, api: str, count: int = 6) -> list[dict]:
    """The last changes that reached main, from their pull request titles."""
    url = f"{api}/repos/{repo}/pulls?state=closed&base=main&sort=updated&direction=desc&per_page=30"
    status, _, body = _get(url, _api(token))
    if status != 200:
        return []
    merged = [pr for pr in json.loads(body) if pr.get("merged_at")]
    merged.sort(key=lambda pr: pr["merged_at"], reverse=True)
    changes = []
    for pr in merged[:count]:
        title = re.sub(r"\s*\(module \d+\)\s*$", "", pr.get("title", "")).strip()
        changes.append({"title": title, "date": pr["merged_at"][:10]})
    return changes


def qr_svg(text: str) -> str:
    """A QR code as an SVG picture, or "" if the qrcode package isn't installed here."""
    try:
        import qrcode
        import qrcode.image.svg
    except ImportError:
        return ""
    code = qrcode.QRCode(error_correction=qrcode.constants.ERROR_CORRECT_M, border=2)
    code.add_data(text)
    code.make(fit=True)
    return code.make_image(image_factory=qrcode.image.svg.SvgPathImage).to_string(
        encoding="unicode"
    )


def human_size(size: int) -> str:
    if size >= 1_000_000:
        return f"{size / 1_000_000:.1f} MB"
    return f"{max(1, round(size / 1000))} KB"


def nice_date(stamp: str) -> str:
    when = datetime.strptime(stamp[:10], "%Y-%m-%d")
    return f"{when.day} {when.strftime('%B %Y')}"


def build(
    out: Path,
    *,
    token: str = "",
    api: str = "https://api.github.com",
    commit: str = "",
    site_url: str = "",
    wait_seconds: float = 600,
    owner_passphrase: str = "",
    contact_email: str = "",
) -> Path:
    name, version = app_info()
    wanted = file_names(name, version)
    if out.exists():
        shutil.rmtree(out)
    out.mkdir(parents=True)

    changes: list[dict] = []
    if token:
        repo = repository()
        release = wait_for_release(repo, token, api, commit, wait_seconds)
        details = fetch_release(release, token, out, wanted)
        changes = recent_changes(repo, token, api)
    else:
        base = f"https://github.com/{repository()}/releases/download/{RELEASE_TAG}"
        details = {
            "files": {kind: {"url": f"{base}/{file}", "size": 0} for kind, file in wanted.items()},
            "published": "",
            "build": {},
        }
        print("No GITHUB_TOKEN: download buttons link to the GitHub release.")

    files = details["files"]
    published = details["published"]
    build_number = str(details["build"].get("build", ""))
    stamp = details["build"].get("date") or published

    def size(kind: str) -> str:
        return human_size(files[kind]["size"]) if files[kind]["size"] else "download"

    build_line = f"Build {build_number}" if build_number else f"Version {version}"
    if published:
        build_line += f" · {nice_date(published)}"

    qr = ""
    if site_url and files["apk"]["url"].startswith("downloads/"):
        picture = qr_svg(f"{site_url.rstrip('/')}/{files['apk']['url']}")
        if picture:
            qr = (
                '<div class="qr-card"><div class="qr">' + picture + "</div>"
                "<p><b>On your phone?</b> Scan this with the camera "
                "to get the Android app.</p></div>"
            )

    change_items = "".join(
        f'<li><time datetime="{html.escape(c["date"])}">{html.escape(nice_date(c["date"]))}</time>'
        f"<span>{html.escape(c['title'])}</span></li>"
        for c in changes
    )
    changes_html = (
        f'<ul class="changes">{change_items}</ul>'
        if change_items
        else '<p class="muted">The list of changes appears once the site can read GitHub.</p>'
    )

    values = {
        "APP_NAME": name,
        "VERSION": version,
        "BUILD_LINE": build_line,
        "BUILD_STAMP": stamp,
        "WIN_SETUP_URL": files["setup"]["url"],
        "WIN_SETUP_SIZE": size("setup"),
        "WIN_ZIP_URL": files["zip"]["url"],
        "WIN_ZIP_SIZE": size("zip"),
        "APK_URL": files["apk"]["url"],
        "APK_SIZE": size("apk"),
        # Link previews (WhatsApp, Discord, X) need a full address for the picture.
        "SITE_URL": site_url.rstrip("/"),
    }
    # The owner area: built only with a passphrase. The footer logo is its only way in,
    # and looks like any other logo.
    owner_link = vault.build_area(out, owner_passphrase, name, build_line)
    logo = '<img src="logo.svg" alt="" width="24" height="24">'
    if owner_link:
        logo = (
            f'<a class="quiet-link" href="{owner_link}" rel="nofollow" tabindex="-1" '
            f'aria-hidden="true">{logo}</a>'
        )
    footer_brand = f"{logo}<span>{html.escape(name)} {html.escape(version)}</span>"
    raw = {"APK_QR": qr, "CHANGES": changes_html, "FOOTER_BRAND": footer_brand}  # safe
    for page_name in ("index.html", "guide.html"):
        page = (SOURCE / page_name).read_text(encoding="utf-8")
        for key, value in values.items():
            page = page.replace("{{" + key + "}}", html.escape(value, quote=True))
        for key, value in raw.items():
            page = page.replace("{{" + key + "}}", value)
        leftover = re.findall(r"\{\{\w+\}\}", page)
        if leftover:
            raise SystemExit(f"Unfilled in {page_name}: {', '.join(leftover)}")
        (out / page_name).write_text(page, encoding="utf-8")
    docs_pages.build_docs(out, {"APP_NAME": name, "VERSION": version})
    legal.build_legal(out, name, version, contact_email, footer_brand)
    for extra in ("site.css", "site.js", "logo.svg", "sw.js", "icon-192.png", "icon-512.png"):
        shutil.copy2(SOURCE / extra, out / extra)
    # The design system: the same tokens and components as the app (docs/design/system.md)
    shutil.copy2(DESIGN_CSS, out / "design.css")
    # Installable (a PWA): its name and icons, so phones and laptops can add it as an app.
    manifest = {
        "name": name,
        "short_name": name,
        "description": "Your phone, as a control deck for streaming and work.",
        "start_url": "./",
        "scope": "./",
        "display": "standalone",
        "background_color": "#0A0912",
        "theme_color": "#0A0912",
        "icons": [
            {"src": "icon-192.png", "sizes": "192x192", "type": "image/png"},
            {"src": "icon-512.png", "sizes": "512x512", "type": "image/png"},
            {"src": "icon-512.png", "sizes": "512x512", "type": "image/png", "purpose": "maskable"},
        ],
    }
    (out / "manifest.webmanifest").write_text(json.dumps(manifest, indent=1), encoding="utf-8")
    # The app's Settings › Updates reads this (only when the person turned it on).
    newest = {"version": version, "build": build_number}
    (out / "version.json").write_text(json.dumps(newest), encoding="utf-8")
    shutil.copytree(SOURCE / "img", out / "img")
    print(f"Built {out} for {name} {version} ({build_line})")
    return out


def main() -> None:
    build(
        HERE / "public",
        token=os.environ.get("GITHUB_TOKEN", "").strip(),
        api=os.environ.get("GITHUB_API_URL", "https://api.github.com"),
        # Netlify sets COMMIT_REF (the change being built) and URL (the site's address).
        commit=os.environ.get("COMMIT_REF", ""),
        site_url=os.environ.get("URL", ""),
        wait_seconds=float(os.environ.get("WAIT_FOR_RELEASE_SECONDS", "600")),
        # The owner's choice (21 November 2026): "mango" until a passphrase is set on
        # Netlify, which then wins. A short word is easy to guess; a longer one is safer.
        owner_passphrase=os.environ.get("OWNER_PASSPHRASE", "").strip() or "mango",
        contact_email=os.environ.get("CONTACT_EMAIL", "").strip(),
    )


if __name__ == "__main__":
    sys.exit(main())
