"""The download website's build: name and version filled in, downloads fetched or linked."""

import json
import threading
from http.server import BaseHTTPRequestHandler, HTTPServer
from pathlib import Path

import pytest

from project_control import APP_NAME, __version__
from website import build as site

NAMES = site.file_names(APP_NAME, __version__)


def test_without_a_token_the_buttons_link_to_the_github_release(tmp_path, monkeypatch):
    monkeypatch.setenv("GITHUB_REPOSITORY", "owner/repo")
    out = site.build(tmp_path / "public", token="")
    page = (out / "index.html").read_text(encoding="utf-8")
    assert f"https://github.com/owner/repo/releases/download/test-build/{NAMES['setup']}" in page
    assert NAMES["apk"] in page and NAMES["zip"] in page
    assert APP_NAME in page and __version__ in page
    assert "{{" not in page
    for name in (
        "site.css",
        "site.js",
        "logo.svg",
        "img/deck.jpg",
        "img/panic.jpg",
        "img/mic-guard.jpg",
    ):
        assert (out / name).exists()
    for image in __import__("re").findall(r'src="(img/[^"]+)"', page):
        assert (out / image).exists(), image


def test_the_page_has_no_outside_scripts_fonts_or_tracking(tmp_path, monkeypatch):
    monkeypatch.setenv("GITHUB_REPOSITORY", "owner/repo")
    page = (site.build(tmp_path / "public") / "index.html").read_text(encoding="utf-8")
    for outside in ('<script src="http', "fonts.googleapis", "analytics", "gtag", "<iframe"):
        assert outside not in page
    assert "Not made by or affiliated with the OBS Project" in page
    assert "Stream Deck" not in page and "co-pilot" not in page.lower()


def test_the_repository_comes_from_netlify(monkeypatch):
    monkeypatch.delenv("GITHUB_REPOSITORY", raising=False)
    monkeypatch.setenv("REPOSITORY_URL", "https://github.com/someone/thing")
    assert site.repository() == "someone/thing"
    monkeypatch.setenv("REPOSITORY_URL", "git@github.com:someone/thing.git")
    assert site.repository() == "someone/thing"


class FakeGitHub(BaseHTTPRequestHandler):
    """The release API, and a file host that refuses any request carrying the token."""

    files = {name: f"bytes of {name}".encode() for name in NAMES.values()}
    files["build-info.json"] = b'{"build": "42", "date": "2026-11-20T14:05Z"}'
    seen_token_at_file_host = False
    release_calls = 0
    target_after = 2  # the release for this change "appears" on the second look
    missing_looks = 0  # looks that find no release (GitHub swapping old for new)

    def log_message(self, *args):
        pass

    def do_GET(self):
        port = self.server.server_address[1]
        if self.path == "/repos/owner/repo/releases/tags/test-build":
            if self.headers.get("Authorization") != "Bearer secret":
                return self._send(401, b"{}")
            if FakeGitHub.missing_looks > 0:
                FakeGitHub.missing_looks -= 1
                return self._send(404, b"{}")
            assets = [
                {"name": name, "url": f"http://127.0.0.1:{port}/assets/{name}"}
                for name in self.files
            ]
            FakeGitHub.release_calls += 1
            target = "abc123" if FakeGitHub.release_calls >= FakeGitHub.target_after else "old"
            body = json.dumps(
                {
                    "assets": assets,
                    "published_at": "2026-11-20T13:03:44Z",
                    "target_commitish": target,
                }
            )
            return self._send(200, body.encode())
        if self.path.startswith("/repos/owner/repo/pulls"):
            pulls = [
                {"title": "Edit the deck (module 12)", "merged_at": "2026-11-20T13:40:00Z"},
                {"title": "Closed without merging", "merged_at": None},
                {"title": "A proper app window", "merged_at": "2026-11-20T13:20:00Z"},
            ]
            return self._send(200, json.dumps(pulls).encode())
        if self.path.startswith("/assets/"):
            name = self.path.split("/")[-1]
            self.send_response(302)
            self.send_header("Location", f"http://127.0.0.1:{port}/files/{name}")
            self.end_headers()
            return None
        if self.path.startswith("/files/"):
            if self.headers.get("Authorization"):
                FakeGitHub.seen_token_at_file_host = True
                return self._send(400, b"two kinds of auth")
            return self._send(200, self.files[self.path.split("/")[-1]])
        return self._send(404, b"")

    def _send(self, code, body):
        self.send_response(code)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)


@pytest.fixture
def github():
    server = HTTPServer(("127.0.0.1", 0), FakeGitHub)
    thread = threading.Thread(target=server.serve_forever, daemon=True)
    thread.start()
    yield f"http://127.0.0.1:{server.server_address[1]}"
    server.shutdown()


def test_with_a_token_the_site_serves_the_files_itself(tmp_path, monkeypatch, github):
    monkeypatch.setenv("GITHUB_REPOSITORY", "owner/repo")
    out = site.build(tmp_path / "public", token="secret", api=github)
    page = (out / "index.html").read_text(encoding="utf-8")
    for name in NAMES.values():
        assert (out / "downloads" / name).read_bytes() == FakeGitHub.files[name]
        assert f'href="downloads/{name}"' in page
    assert "20 November 2026" in page
    assert not FakeGitHub.seen_token_at_file_host
    assert (out / "guide.html").exists()


def test_a_wrong_token_stops_the_build_with_a_reason(tmp_path, monkeypatch, github):
    monkeypatch.setenv("GITHUB_REPOSITORY", "owner/repo")
    with pytest.raises(SystemExit, match="GITHUB_TOKEN"):
        site.build(tmp_path / "public", token="wrong", api=github)


def test_sizes_read_plainly():
    assert site.human_size(13_670_813) == "13.7 MB"
    assert site.human_size(18_107) == "18 KB"
    assert site.human_size(10) == "1 KB"


def test_names_match_what_the_release_builds():
    from scripts.build_windows import slug

    assert site.slug(APP_NAME) == slug()
    root = Path(__file__).resolve().parent.parent
    workflow = (root / ".github/workflows/builds.yml").read_text()
    assert "$slug-setup-$version" in workflow and "$slug-android-$version.apk" in workflow
    # The website (site/) picks the files by the same names
    prepare = (root / "site/scripts/prepare.mjs").read_text()
    assert "-setup-${version}.exe" in prepare and "-android-${version}.apk" in prepare


def test_the_site_waits_for_this_changes_downloads(tmp_path, monkeypatch, github):
    monkeypatch.setenv("GITHUB_REPOSITORY", "owner/repo")
    monkeypatch.setattr(site, "POLL_SECONDS", 0.01)
    FakeGitHub.release_calls = 0
    out = site.build(tmp_path / "public", token="secret", api=github, commit="abc123")
    assert FakeGitHub.release_calls >= 2
    page = (out / "index.html").read_text(encoding="utf-8")
    assert "Build 42" in page and 'data-stamp="2026-11-20T14:05Z"' in page


def test_a_release_missing_for_a_moment_is_waited_out(tmp_path, monkeypatch, github):
    monkeypatch.setenv("GITHUB_REPOSITORY", "owner/repo")
    monkeypatch.setattr(site, "POLL_SECONDS", 0.01)
    FakeGitHub.release_calls = 0
    FakeGitHub.missing_looks = 3
    out = site.build(tmp_path / "public", token="secret", api=github, commit="abc123")
    assert FakeGitHub.missing_looks == 0
    assert (out / "downloads" / NAMES["setup"]).exists()


def test_no_release_at_all_stops_the_build(tmp_path, monkeypatch, github):
    monkeypatch.setenv("GITHUB_REPOSITORY", "owner/repo")
    monkeypatch.setattr(site, "POLL_SECONDS", 0.01)
    FakeGitHub.missing_looks = 10**6
    try:
        with pytest.raises(SystemExit, match="no published test build"):
            site.build(
                tmp_path / "public", token="secret", api=github, commit="abc", wait_seconds=0.05
            )
    finally:
        FakeGitHub.missing_looks = 0


def test_the_site_gives_up_waiting_and_uses_what_there_is(tmp_path, monkeypatch, github):
    monkeypatch.setenv("GITHUB_REPOSITORY", "owner/repo")
    monkeypatch.setattr(site, "POLL_SECONDS", 0.01)
    FakeGitHub.release_calls = -1000  # never the right one
    out = site.build(
        tmp_path / "public", token="secret", api=github, commit="abc123", wait_seconds=0.05
    )
    assert (out / "downloads" / NAMES["setup"]).exists()
    FakeGitHub.release_calls = 0


def test_whats_new_lists_merged_changes_only(tmp_path, monkeypatch, github):
    monkeypatch.setenv("GITHUB_REPOSITORY", "owner/repo")
    page = (site.build(tmp_path / "public", token="secret", api=github) / "index.html").read_text(
        encoding="utf-8"
    )
    assert "Edit the deck</span>" in page  # "(module 12)" taken off
    assert "A proper app window" in page and "Closed without merging" not in page


def test_the_guide_page_is_built_with_its_pictures(tmp_path, monkeypatch):
    monkeypatch.setenv("GITHUB_REPOSITORY", "owner/repo")
    out = site.build(tmp_path / "public")
    guide = (out / "guide.html").read_text(encoding="utf-8")
    assert "{{" not in guide and APP_NAME in guide
    for image in __import__("re").findall(r'src="(img/[^"]+)"', guide):
        assert (out / image).exists(), image


def test_a_phone_qr_code_appears_when_the_site_serves_the_app(tmp_path, monkeypatch, github):
    pytest.importorskip("qrcode")
    monkeypatch.setenv("GITHUB_REPOSITORY", "owner/repo")
    out = site.build(
        tmp_path / "public", token="secret", api=github, site_url="https://example.app"
    )
    page = (out / "index.html").read_text(encoding="utf-8")
    assert 'class="qr-card"' in page and "<svg" in page
    plain = site.build(tmp_path / "plain")  # links to GitHub: no QR, a phone can't use it
    assert 'class="qr-card"' not in (plain / "index.html").read_text(encoding="utf-8")


# The public Docs


def test_every_docs_page_is_built_and_its_links_lead_somewhere(tmp_path, monkeypatch):
    import re as regex

    monkeypatch.setenv("GITHUB_REPOSITORY", "owner/repo")
    out = site.build(tmp_path / "public")
    docs = sorted((out / "docs").glob("*.html"))
    assert len(docs) == len(site.docs_pages.PAGES)
    for page in docs:
        text = page.read_text(encoding="utf-8")
        assert "{{" not in text and APP_NAME in text
        for target in regex.findall(r'(?:href|src)="([^"#:]+)(?:#[^"]*)?"', text):
            assert (page.parent / target).resolve().exists(), f"{page.name} -> {target}"


def test_docs_are_linked_from_the_home_page_and_guide(tmp_path, monkeypatch):
    monkeypatch.setenv("GITHUB_REPOSITORY", "owner/repo")
    out = site.build(tmp_path / "public")
    for name in ("index.html", "guide.html"):
        assert 'href="docs/index.html"' in (out / name).read_text(encoding="utf-8")


def test_docs_say_nothing_about_the_owner_area(tmp_path, monkeypatch):
    monkeypatch.setenv("GITHUB_REPOSITORY", "owner/repo")
    out = site.build(tmp_path / "public")
    for page in (out / "docs").glob("*.html"):
        text = page.read_text(encoding="utf-8").lower()
        # OBS's own names ("OBS Studio", its "Studio Mode") are fine; nothing else may
        # hint at the owner's private area.
        named_by_obs = text.replace("obs studio", "").replace("studio mode", "")
        assert "studio" not in named_by_obs
        assert "passphrase" not in text and "encrypt" not in text
        assert "stream deck" not in text and "co-pilot" not in text  # brand words


def test_the_site_is_installable_as_an_app(tmp_path, monkeypatch):
    monkeypatch.setenv("GITHUB_REPOSITORY", "owner/repo")
    out = site.build(tmp_path / "public")
    manifest = json.loads((out / "manifest.webmanifest").read_text(encoding="utf-8"))
    assert manifest["name"] == APP_NAME and manifest["display"] == "standalone"
    for icon in manifest["icons"]:
        assert (out / icon["src"]).read_bytes()[:8] == b"\x89PNG\r\n\x1a\n"
    assert (out / "sw.js").exists()
    sw = (out / "sw.js").read_text(encoding="utf-8")
    assert "/downloads/" in sw and "/s/" in sw  # downloads and the private area never stored
    page = (out / "index.html").read_text(encoding="utf-8")
    assert 'rel="manifest"' in page and 'rel="apple-touch-icon"' in page


def test_the_site_says_its_version_for_the_apps_update_check(tmp_path):
    from project_control import __version__

    out = site.build(tmp_path / "public")
    assert json.loads((out / "version.json").read_text())["version"] == __version__


# The legal pages


def test_the_legal_pages_are_built_and_linked(tmp_path, monkeypatch):
    import re as regex

    monkeypatch.setenv("GITHUB_REPOSITORY", "owner/repo")
    out = site.build(tmp_path / "public")
    for name in ("privacy.html", "terms.html", "licenses.html"):
        text = (out / name).read_text(encoding="utf-8")
        assert "{{" not in text and APP_NAME in text
        assert 'aria-current="page"' in text
        for target in regex.findall(r'(?:href|src)="([^"#:]+)(?:#[^"]*)?"', text):
            assert (out / target).resolve().exists(), f"{name} -> {target}"
    home = (out / "index.html").read_text(encoding="utf-8")
    assert 'href="privacy.html"' in home and 'href="terms.html"' in home
    assert not (out / ".well-known").exists()  # no contact yet, so no security.txt


def test_the_contact_comes_from_netlify_never_the_code(tmp_path, monkeypatch):
    monkeypatch.setenv("GITHUB_REPOSITORY", "owner/repo")
    out = site.build(tmp_path / "public", contact_email="help@example.com")
    assert 'href="mailto:help@example.com"' in (out / "privacy.html").read_text(encoding="utf-8")
    assert "mailto:help@example.com" in (out / ".well-known" / "security.txt").read_text()
    odd = site.build(tmp_path / "odd", contact_email='x"><script>@a.b')
    assert "<script>@" not in (odd / "privacy.html").read_text(encoding="utf-8")
