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
import urllib.error
import urllib.request
from datetime import datetime
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
SOURCE = HERE / "src"
RELEASE_TAG = "test-build"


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


def fetch_release(repo: str, token: str, api: str, out: Path, wanted: dict[str, str]) -> dict:
    """Download the wanted files from the release into out/downloads. Returns their details."""
    auth = {
        "Authorization": f"Bearer {token}",
        "Accept": "application/vnd.github+json",
        "User-Agent": "website-build",
    }
    status, _, body = _get(f"{api}/repos/{repo}/releases/tags/{RELEASE_TAG}", auth)
    if status != 200:
        raise SystemExit(
            f"GitHub said {status} for the release. Check GITHUB_TOKEN can read {repo}."
        )
    release = json.loads(body)
    assets = {asset["name"]: asset for asset in release.get("assets", [])}
    folder = out / "downloads"
    folder.mkdir(parents=True, exist_ok=True)
    found = {}
    for kind, name in wanted.items():
        asset = assets.get(name)
        if asset is None:
            raise SystemExit(f"The release has no {name}. Did the last build finish?")
        headers = {**auth, "Accept": "application/octet-stream"}
        status, response_headers, data = _get(asset["url"], headers)
        if status in (301, 302, 303, 307, 308):
            # The file itself lives elsewhere; that server must not get our token.
            location = response_headers.get("Location") or response_headers.get("location")
            status, _, data = _get(location, {"User-Agent": "website-build"})
        if status != 200:
            raise SystemExit(f"Couldn't download {name}: {status}")
        (folder / name).write_bytes(data)
        found[kind] = {"url": f"downloads/{name}", "size": len(data)}
        print(f"Fetched {name} ({human_size(len(data))})")
    return {"files": found, "published": release.get("published_at", "")}


def human_size(size: int) -> str:
    if size >= 1_000_000:
        return f"{size / 1_000_000:.1f} MB"
    return f"{max(1, round(size / 1000))} KB"


def build(out: Path, *, token: str = "", api: str = "https://api.github.com") -> Path:
    name, version = app_info()
    wanted = file_names(name, version)
    if out.exists():
        shutil.rmtree(out)
    out.mkdir(parents=True)

    if token:
        details = fetch_release(repository(), token, api, out, wanted)
    else:
        base = f"https://github.com/{repository()}/releases/download/{RELEASE_TAG}"
        details = {
            "files": {kind: {"url": f"{base}/{file}", "size": 0} for kind, file in wanted.items()},
            "published": "",
        }
        print("No GITHUB_TOKEN: download buttons link to the GitHub release.")

    files = details["files"]
    published = details["published"]
    date = ""
    if published:
        when = datetime.strptime(published[:10], "%Y-%m-%d")
        date = f" · {when.day} {when.strftime('%B %Y')}"

    def size(kind: str) -> str:
        return human_size(files[kind]["size"]) if files[kind]["size"] else "download"

    values = {
        "APP_NAME": name,
        "VERSION": version,
        "RELEASE_DATE": date,
        "WIN_SETUP_URL": files["setup"]["url"],
        "WIN_SETUP_SIZE": size("setup"),
        "WIN_ZIP_URL": files["zip"]["url"],
        "WIN_ZIP_SIZE": size("zip"),
        "APK_URL": files["apk"]["url"],
        "APK_SIZE": size("apk"),
    }
    page = (SOURCE / "index.html").read_text(encoding="utf-8")
    for key, value in values.items():
        page = page.replace("{{" + key + "}}", html.escape(value, quote=True))
    leftover = re.findall(r"\{\{\w+\}\}", page)
    if leftover:
        raise SystemExit(f"Unfilled in index.html: {', '.join(leftover)}")
    (out / "index.html").write_text(page, encoding="utf-8")
    for extra in ("site.css", "site.js", "logo.svg"):
        shutil.copy2(SOURCE / extra, out / extra)
    shutil.copytree(SOURCE / "img", out / "img")
    print(f"Built {out} for {name} {version}")
    return out


def main() -> None:
    build(
        HERE / "public",
        token=os.environ.get("GITHUB_TOKEN", "").strip(),
        api=os.environ.get("GITHUB_API_URL", "https://api.github.com"),
    )


if __name__ == "__main__":
    sys.exit(main())
