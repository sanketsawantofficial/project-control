"""Vertical streams on the real phone page: keys for the vertical canvas light up when the
plugin says so, and the vertical stream shows next to the main one."""

import os

import pytest

from project_control.core.actions import FakeLaptop
from project_control.core.deckgen import deck_from_obs
from project_control.core.hub import Hub
from project_control.link.pairing import PairedPhones
from project_control.obs import ObsClient
from project_control.obs.fake import FakeObs
from project_control.web.server import Server
from tests.test_phone_e2e import SEEN, Rig, free_port, until

playwright_api = pytest.importorskip("playwright.async_api")
UPRIGHT = ("Vertical main", "Vertical chat")


@pytest.fixture
async def vrig(tmp_path):
    from project_control.app import EVENTS

    async with FakeObs(vertical=UPRIGHT) as fake:
        obs = ObsClient(fake.host, fake.port, events=EVENTS)
        await obs.connect()
        hub = Hub(await deck_from_obs(obs), FakeLaptop())
        phones = PairedPhones(tmp_path / "phones.json")
        server = Server(hub, phones)
        runner = await server.serve([], free_port())
        await hub.attach(obs)
        try:
            async with playwright_api.async_playwright() as p:
                path = "/opt/pw-browsers/chromium"
                options = {"executable_path": path} if os.path.exists(path) else {}
                try:
                    browser = await p.chromium.launch(**options)
                except Exception as error:
                    pytest.skip(f"Chromium isn't available: {error}")
                page = await browser.new_page(viewport={"width": 400, "height": 800})
                await page.add_init_script(SEEN)
                yield Rig(fake, hub, server, phones, page, f"http://127.0.0.1:{server.port}")
                await browser.close()
        finally:
            await obs.close()
            await runner.cleanup()


async def test_the_vertical_stream_on_the_phone(vrig: Rig):
    await vrig.open_paired()
    await vrig.page.wait_for_selector("#vtally:has-text('Vertical off air')")
    await vrig.page.click("#pages button:has-text('Vertical')")
    await vrig.page.wait_for_selector(".key.on:has-text('Vertical main')")
    await vrig.page.click(".key:has-text('Vertical chat')")
    await until(lambda: vrig.fake.vertical_scene == "Vertical chat")
    await vrig.page.wait_for_selector(".key.on:has-text('Vertical chat')")
    await vrig.page.click(".key:has-text('Vertical live')")
    await until(lambda: vrig.fake.vertical_streaming)
    await vrig.page.wait_for_selector("#vtally.live:has-text('Vertical live')")
    assert "Off air" in await vrig.page.inner_text("#tally")  # the main stream is its own
