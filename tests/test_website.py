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
    seen_token_at_file_host = False

    def log_message(self, *args):
        pass

    def do_GET(self):
        port = self.server.server_address[1]
        if self.path == "/repos/owner/repo/releases/tags/test-build":
            if self.headers.get("Authorization") != "Bearer secret":
                return self._send(401, b"{}")
            assets = [
                {"name": name, "url": f"http://127.0.0.1:{port}/assets/{name}"}
                for name in self.files
            ]
            body = json.dumps({"assets": assets, "published_at": "2026-11-20T13:03:44Z"})
            return self._send(200, body.encode())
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
    workflow = (Path(__file__).resolve().parent.parent / ".github/workflows/builds.yml").read_text()
    assert "-setup-$version" in workflow and "'-android-'" in workflow
