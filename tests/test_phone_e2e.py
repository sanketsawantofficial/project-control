"""The whole deck, end to end: stand-in OBS, the laptop server, and the real phone page
running in a headless Chromium. Skipped where Playwright's Chromium isn't installed.
"""

import asyncio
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
LOUD = 0.3


def free_port() -> int:
    with socket.socket() as probe:
        probe.bind(("127.0.0.1", 0))
        return probe.getsockname()[1]


class Rig:
    def __init__(self, fake, hub, server, phones, page, base):
        self.fake = fake
        self.hub = hub
        self.server = server
        self.phones = phones
        self.page = page
        self.base = base

    async def open_paired(self) -> None:
        phone = self.phones.add("Test phone")
        await self.page.goto(f"{self.base}/#p={phone.id}&s={phone.secret}")
        await self.page.wait_for_selector(".key")


@pytest.fixture
async def rig(tmp_path):
    from project_control.app import EVENTS

    async with FakeObs() as fake:
        settings = build_deck(fake.scenes, mic=MIC, camera="Webcam", replay=True)
        hub = Hub(settings, FakeLaptop())
        phones = PairedPhones(tmp_path / "phones.json")
        server = Server(hub, phones)
        runner = await server.serve([], free_port())
        obs = ObsClient(fake.host, fake.port, events=EVENTS)
        await obs.connect()
        await hub.attach(obs)
        try:
            async with playwright_api.async_playwright() as p:
                # Cloud sessions keep a ready Chromium here; elsewhere Playwright finds its own.
                path = "/opt/pw-browsers/chromium"
                options = {"executable_path": path} if os.path.exists(path) else {}
                try:
                    browser = await p.chromium.launch(**options)
                except Exception as error:  # no browser on this computer
                    pytest.skip(f"Chromium isn't available: {error}")
                page = await browser.new_page(viewport={"width": 400, "height": 800})
                yield Rig(fake, hub, server, phones, page, f"http://127.0.0.1:{server.port}")
                await browser.close()
        finally:
            await obs.close()
            await runner.cleanup()


async def until(check, timeout: float = 3.0) -> None:
    deadline = asyncio.get_running_loop().time() + timeout
    while not check():
        if asyncio.get_running_loop().time() > deadline:
            raise AssertionError("timed out waiting")
        await asyncio.sleep(0.02)


async def test_an_unpaired_phone_is_asked_to_pair(rig: Rig):
    await rig.page.goto(rig.base + "/")
    await rig.page.wait_for_selector("#pair:not([hidden])")
    assert "Pair this phone" in await rig.page.inner_text("#pair")


async def test_the_qr_secret_leaves_the_address_bar(rig: Rig):
    await rig.open_paired()
    assert "#" not in rig.page.url


async def test_a_scene_key_switches_and_lights_only_when_obs_confirms(rig: Rig):
    await rig.open_paired()
    keys = rig.page.locator(".key")
    assert await keys.count() == 8  # 5 scenes, Mic, Cam, Clip
    await rig.page.click(".key:has-text('Gameplay')")
    await until(lambda: rig.fake.current_scene == "Gameplay")
    await rig.page.wait_for_selector(".key.on:has-text('Gameplay')")
    assert "On air" in await rig.page.inner_text(".key.on")
    assert "Switched to Gameplay" in await rig.page.inner_text("#toast")
    assert await rig.page.inner_text("#scene") == "Gameplay"


async def test_a_change_made_in_obs_shows_on_the_phone(rig: Rig):
    await rig.open_paired()
    await rig.fake.set_scene("BRB")
    await rig.page.wait_for_selector(".key.on:has-text('BRB')")


async def test_mic_button_mutes_and_says_so_in_words(rig: Rig):
    await rig.open_paired()
    await rig.page.click("#mic")
    await until(lambda: rig.fake.muted[MIC])
    await rig.page.wait_for_selector("#mic.muted")
    assert await rig.page.inner_text("#mic") == "Mic muted"


async def test_panic_and_undo(rig: Rig):
    await rig.open_paired()
    await rig.fake.set_scene("Gameplay")
    await rig.page.click("#panic")
    await until(lambda: rig.fake.current_scene == "BRB")
    assert rig.fake.muted[MIC]
    assert not rig.fake.visible("Gameplay", "Webcam")
    await rig.page.wait_for_selector("#undo:not([disabled])")
    await rig.page.click("#undo")
    await until(lambda: rig.fake.current_scene == "Gameplay")
    assert not rig.fake.muted[MIC]
    assert rig.fake.visible("Gameplay", "Webcam")


async def test_mic_guard_alert_and_unmute_now(rig: Rig):
    await rig.open_paired()
    await rig.fake.set_muted(MIC, True)
    rig.fake.levels[MIC] = LOUD
    rig.fake.start_meters()
    try:
        await rig.page.wait_for_selector("#alert:not([hidden])", timeout=5000)
        assert "your mic is muted" in await rig.page.inner_text("#alertText")
        await rig.page.click("#unmuteNow")
        await until(lambda: not rig.fake.muted[MIC])
        await rig.page.wait_for_selector("#alert", state="hidden")
    finally:
        rig.fake.stop_meters()


async def test_the_phone_greys_out_when_obs_closes_and_comes_back(rig: Rig):
    await rig.open_paired()
    rig.hub.detach("OBS closed. The deck comes back when OBS opens.")
    await rig.page.wait_for_selector("#banner:has-text('OBS closed')")
    assert await rig.page.locator(".key[disabled]").count() == 8
    obs = ObsClient(rig.fake.host, rig.fake.port)
    await obs.connect()
    await rig.hub.attach(obs)
    await rig.page.wait_for_selector("#banner", state="hidden")
    await obs.close()


async def test_a_removed_phone_has_to_pair_again(rig: Rig):
    await rig.open_paired()
    phone = rig.phones.all()[0]
    rig.phones.remove(phone.id)
    rig.server.close_phone(phone.id)
    await rig.page.wait_for_selector("#pair:not([hidden])", timeout=6000)


async def test_labels_are_shown_as_text_never_as_html(rig: Rig, tmp_path):
    rig.fake.scenes.append("<img src=x onerror=alert(1)>")
    from project_control.core.deckgen import build_deck as rebuild

    rig.hub.use_settings(rebuild(rig.fake.scenes, mic=MIC, camera="", replay=False))
    await rig.open_paired()
    assert await rig.page.locator(".key img").count() == 0
    assert await rig.page.locator(".key:has-text('<img src=x')").count() == 1


async def test_pairing_with_a_typed_code_needs_the_laptop_to_say_yes(rig: Rig):
    code = rig.server.new_code()
    await rig.page.goto(rig.base + "/")
    await rig.page.fill("#code", code)
    await rig.page.click("#codeForm button")
    await until(lambda: bool(rig.server._waiting))
    waiting = next(iter(rig.server._waiting.values()))
    waiting.approved.set_result(True)
    await rig.page.wait_for_selector(".key")
    assert len(rig.phones.all()) == 1


async def test_a_wrong_typed_code_is_refused(rig: Rig):
    rig.server.new_code()
    await rig.page.goto(rig.base + "/")
    await rig.page.fill("#code", "000000" if rig.server._code != "000000" else "111111")
    await rig.page.click("#codeForm button")
    await rig.page.wait_for_selector("#pairNote:has-text('didn')")
    assert rig.phones.all() == []
