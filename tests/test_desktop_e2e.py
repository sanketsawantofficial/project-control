"""The laptop app window, end to end in a headless Chromium, against the stand-in OBS."""

import os
import socket

import pytest

from project_control.core.actions import FakeLaptop
from project_control.core.deckgen import build_deck
from project_control.core.hub import Hub
from project_control.link.pairing import PairedPhones
from project_control.obs import ObsClient
from project_control.obs.fake import FakeObs
from project_control.web.server import Server

playwright_api = pytest.importorskip("playwright.async_api")
MIC = "Mic/Aux"


def free_port() -> int:
    with socket.socket() as probe:
        probe.bind(("127.0.0.1", 0))
        return probe.getsockname()[1]


@pytest.fixture
async def window(tmp_path):
    from project_control.app import EVENTS
    from project_control.core.settings import save

    async with FakeObs() as fake:
        saved = []
        hub = Hub(
            build_deck(fake.scenes, mic=MIC, camera="Webcam", replay=True),
            FakeLaptop(),
            save=lambda s: (saved.append(s), save(tmp_path / "settings.json", s)),
        )
        server = Server(hub, PairedPhones(tmp_path / "phones.json"))
        runner = await server.serve([], free_port())
        obs = ObsClient(fake.host, fake.port, events=EVENTS)
        await obs.connect()
        await hub.attach(obs)
        try:
            async with playwright_api.async_playwright() as p:
                path = "/opt/pw-browsers/chromium"
                options = {"executable_path": path} if os.path.exists(path) else {}
                try:
                    browser = await p.chromium.launch(**options)
                except Exception as error:
                    pytest.skip(f"Chromium isn't available: {error}")
                page = await browser.new_page(viewport={"width": 1180, "height": 800})
                page.on("dialog", lambda dialog: dialog.accept("Music"))
                await page.goto(server.app_url)
                await page.wait_for_selector("#tallyText:has-text('Off air')")
                yield page, fake, hub, saved
                await browser.close()
        finally:
            await obs.close()
            await runner.cleanup()


async def test_home_shows_what_obs_confirmed_and_panic_works(window):
    page, fake, hub, saved = window
    await fake.set_scene("Gameplay")
    await page.wait_for_selector("#scene:has-text('Gameplay')")
    await page.click("#panic")
    await page.wait_for_selector("#undo:not([disabled])")
    assert fake.current_scene == "BRB" and fake.muted[MIC]
    await page.click("#undo")
    await page.wait_for_selector("#undo[disabled]")
    assert fake.current_scene == "Gameplay"


async def test_edit_the_deck_and_save(window):
    page, fake, hub, saved = window
    await page.goto(page.url.split("#")[0] + "#deck")
    await page.click("#editToggle")
    await page.wait_for_selector(".key.add")
    # Add a key that saves a clip
    await page.click(".key.add")
    await page.select_option("#kDo", "replay.save")
    await page.fill("#kLabel", "Clip it")
    await page.click("#kDone")
    # Change the first key to show/hide the webcam
    await page.click("#deckKeys .key >> nth=0")
    await page.select_option("#kDo", "show.toggle")
    await page.select_option("#kf-source", "Webcam")
    await page.fill("#kLabel", "Webcam")
    await page.click("#kDone")
    # A new page, renamed through the prompt
    await page.click("#pageAdd")
    await page.click("#pageRename")
    # Panic: also hide Desktop Audio? No: mute it
    await page.select_option("#panicKind", "mute")
    await page.select_option("#panicTarget", "Desktop Audio")
    await page.click("#panicAddBtn")
    await page.click("#editToggle")  # Save
    await page.wait_for_selector("#toast:has-text('Saved')")

    settings = hub.settings
    first = settings.pages[0].keys
    assert first[0].label == "Webcam" and first[0].action.do == "show.toggle"
    assert first[0].action.fields == {"source": "Webcam"}
    assert first[-1].label == "Clip it" and first[-1].action.do == "replay.save"
    assert [p.name for p in settings.pages] == ["Main", "Music"]
    assert (
        settings.panic[-1].do == "mute" and settings.panic[-1].fields["source"] == "Desktop Audio"
    )
    assert saved, "the change was written to the settings file"


async def test_a_bad_key_is_not_saved_and_says_why(window):
    page, fake, hub, saved = window
    before = hub.settings
    await page.goto(page.url.split("#")[0] + "#deck")
    await page.click("#editToggle")
    await page.click("#deckKeys .key >> nth=0")
    await page.select_option("#kDo", "website")
    await page.fill("#kf-url", "javascript:alert(1)")
    await page.click("#kDone")
    await page.click("#editToggle")
    await page.wait_for_selector("#toast:has-text('Not saved')")
    assert hub.settings == before and not saved


async def test_cancel_throws_the_draft_away(window):
    page, fake, hub, saved = window
    before = hub.settings
    await page.goto(page.url.split("#")[0] + "#deck")
    await page.click("#editToggle")
    await page.click("#deckKeys .key >> nth=0")
    await page.click("#kDelete")
    await page.click("#editCancel")
    assert await page.locator("#deckKeys .key").count() == len(before.pages[0].keys)
    assert hub.settings == before
