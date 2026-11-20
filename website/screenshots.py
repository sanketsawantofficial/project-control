"""Take the website's pictures from the real phone page, with the stand-in OBS.

    python website/screenshots.py

Writes website/src/img/*.jpg. Run it again after the phone page's look changes, so
the website never shows a screen the app doesn't have. Needs Playwright's Chromium.
"""

import asyncio
import os
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT))

from playwright.async_api import async_playwright  # noqa: E402

from project_control.app import EVENTS  # noqa: E402
from project_control.core.actions import FakeLaptop  # noqa: E402
from project_control.core.deckgen import build_deck  # noqa: E402
from project_control.core.hub import Hub  # noqa: E402
from project_control.link.pairing import PairedPhones  # noqa: E402
from project_control.obs import ObsClient  # noqa: E402
from project_control.obs.fake import FakeObs  # noqa: E402
from project_control.web.server import Server  # noqa: E402

OUT = Path(__file__).resolve().parent / "src" / "img"
MIC = "Mic/Aux"
PHONE = {"width": 360, "height": 740}
DESKTOP = {"width": 1180, "height": 760}
SHOTS = (
    "deck.jpg",
    "panic.jpg",
    "mic-guard.jpg",
    "app-home.jpg",
    "app-phones.jpg",
    "app-deck.jpg",
    "app-micguard.jpg",
)


async def main() -> None:
    OUT.mkdir(parents=True, exist_ok=True)
    async with FakeObs() as fake:
        hub = Hub(build_deck(fake.scenes, mic=MIC, camera="Webcam", replay=True), FakeLaptop())
        phones = PairedPhones(Path(tempfile.mkdtemp()) / "phones.json")
        server = Server(hub, phones)
        runner = await server.serve([], 18731)
        obs = ObsClient(fake.host, fake.port, events=EVENTS)
        await obs.connect()
        await hub.attach(obs)
        await fake.set_output("stream", True)
        fake.stream_started -= 3723  # live for 1:02:03
        await obs.close()
        obs = ObsClient(fake.host, fake.port, events=EVENTS)
        await obs.connect()
        await hub.attach(obs)  # so the live clock starts from OBS's own duration
        await fake.set_scene("Gameplay")
        phone = phones.add("Phone")
        path = "/opt/pw-browsers/chromium"
        options = {"executable_path": path} if os.path.exists(path) else {}
        async with async_playwright() as p:
            browser = await p.chromium.launch(**options)
            page = await browser.new_page(viewport=PHONE, device_scale_factor=2)
            await page.goto(f"http://127.0.0.1:{server.port}/#p={phone.id}&s={phone.secret}")
            await page.wait_for_selector(".key.on")
            await asyncio.sleep(0.5)
            await page.screenshot(path=str(OUT / "deck.jpg"), type="jpeg", quality=82)

            await page.click("#panic")
            await page.wait_for_selector("#undo:not([disabled])")
            await asyncio.sleep(2.5)  # let the toast fade
            await page.evaluate("document.getElementById('toast').className = 'toast'")
            await page.screenshot(path=str(OUT / "panic.jpg"), type="jpeg", quality=82)
            await page.click("#undo")
            await asyncio.sleep(0.5)

            fake.levels[MIC] = 0.3
            await fake.set_muted(MIC, True)
            fake.start_meters()
            await page.wait_for_selector("#alert:not([hidden])", timeout=8000)
            await page.screenshot(path=str(OUT / "mic-guard.jpg"), type="jpeg", quality=82)
            fake.stop_meters()
            await fake.set_muted(MIC, False)
            fake.levels[MIC] = 0.0

            # The laptop app window
            desk = await browser.new_page(viewport=DESKTOP, device_scale_factor=1.5)
            await desk.goto(server.app_url)
            await desk.wait_for_selector("#tallyText:has-text('Live')")
            await asyncio.sleep(0.6)
            await desk.screenshot(path=str(OUT / "app-home.jpg"), type="jpeg", quality=80)
            await desk.goto(server.app_url + "#phones")
            await desk.click("#showQr")
            await desk.wait_for_selector("#qr svg")
            await desk.screenshot(path=str(OUT / "app-phones.jpg"), type="jpeg", quality=80)
            await desk.goto(server.app_url + "#deck")
            await desk.click("#editToggle")
            await desk.wait_for_selector(".key.add")
            await desk.click("#deckKeys .key >> nth=6")
            await asyncio.sleep(0.4)
            await desk.screenshot(path=str(OUT / "app-deck.jpg"), type="jpeg", quality=80)
            await desk.goto(server.app_url + "#micguard")
            await asyncio.sleep(1.2)
            await desk.screenshot(path=str(OUT / "app-micguard.jpg"), type="jpeg", quality=80)
            await browser.close()
        await obs.close()
        await runner.cleanup()
    for name in SHOTS:
        print(f"{name}: {(OUT / name).stat().st_size // 1000} KB")


if __name__ == "__main__":
    asyncio.run(main())
