"""The owner area: built only with a passphrase, unreadable without it, opens in a browser."""

import json
import os
import re
import threading
from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer

import pytest

from website import build as site

InvalidTag = pytest.importorskip("cryptography.exceptions").InvalidTag

vault = site.vault
PASS = "correct horse battery staple"

pytestmark = pytest.mark.skipif(not vault.available(), reason="markdown/cryptography missing")


@pytest.fixture
def built(tmp_path, monkeypatch):
    monkeypatch.setenv("GITHUB_REPOSITORY", "owner/repo")
    return site.build(tmp_path / "public", owner_passphrase=PASS)


def test_no_passphrase_means_no_area_and_no_link(tmp_path, monkeypatch):
    monkeypatch.setenv("GITHUB_REPOSITORY", "owner/repo")
    out = site.build(tmp_path / "public")
    assert not (out / "s").exists()
    assert "quiet-link" not in (out / "index.html").read_text(encoding="utf-8")


def test_the_area_is_encrypted_and_opens_with_the_passphrase(built):
    folder = built / "s" / vault.area_slug(PASS)
    sealed = json.loads((folder / "vault.json").read_text())
    raw = (folder / "vault.json").read_text()
    for secret_word in ("Feature map", "Decisions", "Wireframes", "Deckhand"):
        assert secret_word not in raw  # nothing readable on the website
    bundle = vault.decrypt(PASS, sealed)
    titles = [page["title"] for page in bundle["pages"]]
    assert {"Dashboard", "Feature map", "Wireframes", "Screens", "Branding"} <= set(titles)
    with pytest.raises(InvalidTag):
        vault.decrypt("wrong guess", sealed)


def test_the_only_way_in_is_the_footer_logo(built):
    page = (built / "index.html").read_text(encoding="utf-8")
    slug = vault.area_slug(PASS)
    assert page.count(f"s/{slug}/") == 1
    link = re.search(r'<a class="quiet-link"[^>]*>(.*?)</a>', page).group(1)
    assert link.startswith("<img") and re.sub(r"<[^>]+>", "", link).strip() == ""  # logo only
    shell = (built / "s" / slug / "index.html").read_text(encoding="utf-8")
    assert 'name="robots" content="noindex' in shell and "{{" not in shell


def test_links_between_docs_become_pages(built):
    bundle = vault.decrypt(
        PASS, json.loads((built / "s" / vault.area_slug(PASS) / "vault.json").read_text())
    )
    feature_map = next(p for p in bundle["pages"] if p["id"] == "feature-map")
    assert 'href="#wireframes-text"' in feature_map["html"]


@pytest.fixture
def served(built):
    handler = partial(SimpleHTTPRequestHandler, directory=str(built))
    handler.log_message = lambda *a: None
    server = ThreadingHTTPServer(("127.0.0.1", 0), handler)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    yield f"http://127.0.0.1:{server.server_address[1]}"
    server.shutdown()


async def test_the_browser_opens_it_with_the_passphrase_only(served):
    playwright_api = pytest.importorskip("playwright.async_api")
    async with playwright_api.async_playwright() as p:
        path = "/opt/pw-browsers/chromium"
        options = {"executable_path": path} if os.path.exists(path) else {}
        try:
            browser = await p.chromium.launch(**options)
        except Exception as error:
            pytest.skip(f"Chromium isn't available: {error}")
        page = await browser.new_page()
        await page.goto(served + "/")
        await page.click(".quiet-link", force=True)
        await page.wait_for_selector("#lockForm")
        await page.fill("#pass", "wrong guess")
        await page.click("#openBtn")
        await page.wait_for_selector("#lockNote:has-text('didn')", timeout=15000)
        assert await page.locator("#studio").is_hidden()
        await page.fill("#pass", PASS)
        await page.click("#openBtn")
        await page.wait_for_selector("#studio:not([hidden])", timeout=15000)
        assert "Dashboard" in await page.inner_text("#doc")
        await page.click("#nav a[data-id='wireframes']")
        await page.wait_for_selector(".wf-board")
        await page.fill("#search", "Mic Guard")
        assert await page.locator("#nav a").count() >= 1
        await browser.close()
