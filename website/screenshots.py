"""Take the website's pictures from the real phone page, with the stand-in OBS.

    python website/screenshots.py

Writes website/src/img/*.jpg. Run it again after the phone page's look changes, so
the website never shows a screen the app doesn't have. Needs Playwright's Chromium.
"""

import asyncio
import json
import os
import sys
import tempfile
from dataclasses import replace
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT))

from playwright.async_api import async_playwright  # noqa: E402

from project_control.app import EVENTS  # noqa: E402
from project_control.core.actions import FakeLaptop  # noqa: E402
from project_control.core.deckgen import build_deck  # noqa: E402
from project_control.core.hub import Hub  # noqa: E402
from project_control.core.settings import Action, Key, Page  # noqa: E402
from project_control.core.sharing import export_decks  # noqa: E402
from project_control.link.pairing import PairedPhones  # noqa: E402
from project_control.obs import ObsClient  # noqa: E402
from project_control.obs.fake import FakeObs  # noqa: E402
from project_control.web.server import Server  # noqa: E402

OUT = Path(__file__).resolve().parent / "src" / "img"
# The pictures show the screens past the first-run tour and tips.
SEEN = "localStorage.setItem('deck.tourDone', '1'); localStorage.setItem('deck.tipsSeen', '1');"
MIC = "Mic/Aux"
PHONE = {"width": 360, "height": 740}
DESKTOP = {"width": 1180, "height": 760}
SHOTS = (
    "deck.jpg",
    "decks.jpg",
    "folder.jpg",
    "meetings.jpg",
    "work.jpg",
    "panic.jpg",
    "steps.jpg",
    "look.jpg",
    "vertical.jpg",
    "check.jpg",
    "mic-guard.jpg",
    "app-home.jpg",
    "app-chooser.jpg",
    "app-phones.jpg",
    "app-deck.jpg",
    "app-micguard.jpg",
    "app-import.jpg",
    "app-settings.jpg",
    "app-bar.jpg",
    "list.jpg",
    "small.jpg",
    "dock.jpg",
    "chat.jpg",
    "sounds.jpg",
    "app-sounds.jpg",
    "audio.jpg",
    "pictures.jpg",
    "hindi.jpg",
)


async def main() -> None:
    OUT.mkdir(parents=True, exist_ok=True)
    async with FakeObs(vertical=("Vertical main", "Vertical chat", "Vertical BRB")) as fake:
        streaming = build_deck(
            fake.scenes, mic=MIC, camera="Webcam", replay=True, vertical=fake.vertical_scenes
        )
        go_live = Key(  # a key with several steps, first on the deck, in orange
            "Go live",
            Action("scene", {"name": "Starting soon"}),
            then=(
                Action("wait", {"seconds": "3"}),
                Action("unmute", {"source": MIC}),
                Action("stream.start"),
            ),
            color="orange",
        )
        more = Key.folder_of(  # a folder, last on the deck, in purple
            "More",
            (
                Page(
                    "More",
                    (
                        Key("Record", Action("record.toggle")),
                        Key("Start stream", Action("stream.start")),
                        Key("End stream", Action("stream.stop")),
                        Key("Webcam", Action("show.toggle", {"source": "Webcam"})),
                    ),
                ),
            ),
            color="purple",
        )
        main_page = streaming.pages[0]
        keys = (go_live, *main_page.keys, more)
        streaming = streaming.with_pages((replace(main_page, keys=keys), *streaming.pages[1:]))
        hub = Hub(replace(streaming, welcomed=True), FakeLaptop())
        await hub.add_templates(["meetings", "work", "everyday"])  # a deck for each use
        hub.use_profile("Streaming")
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
        phone = phones.add("ASUS_X00TD")
        path = "/opt/pw-browsers/chromium"
        options = {"executable_path": path} if os.path.exists(path) else {}
        async with async_playwright() as p:
            browser = await p.chromium.launch(**options)
            page = await browser.new_page(viewport=PHONE, device_scale_factor=2)
            await page.add_init_script(SEEN)
            await page.goto(f"http://127.0.0.1:{server.port}/#p={phone.id}&s={phone.secret}")
            await page.wait_for_selector(".key.on")
            await asyncio.sleep(0.5)
            await page.screenshot(path=str(OUT / "deck.jpg"), type="jpeg", quality=82)

            # Inside a folder: Back first, then its keys
            await page.click(".key.folder")
            await page.wait_for_selector(".key.back")
            await asyncio.sleep(0.4)
            await page.screenshot(path=str(OUT / "folder.jpg"), type="jpeg", quality=82)
            await page.click(".key.back")
            await page.wait_for_selector(".key.folder")

            # Your decks: tap the deck's name to switch
            await page.click("#deckChip")
            await page.wait_for_selector("#sheet.open")
            await asyncio.sleep(0.5)
            await page.screenshot(path=str(OUT / "decks.jpg"), type="jpeg", quality=82)
            await page.click("#sheetList button:has-text('Meetings')")
            await page.wait_for_selector(".key:has-text('Raise hand')")
            await asyncio.sleep(2.5)  # let the toast fade
            await page.screenshot(path=str(OUT / "meetings.jpg"), type="jpeg", quality=82)
            hub.use_profile("Streaming")
            await page.wait_for_selector(".key.on")

            await page.click("#panic")
            await page.wait_for_selector("#undo:not([disabled])")
            await asyncio.sleep(2.5)  # let the toast fade
            await page.evaluate("document.getElementById('toast').className = 'toast'")
            await page.screenshot(path=str(OUT / "panic.jpg"), type="jpeg", quality=82)
            await page.click("#undo")
            await asyncio.sleep(0.5)

            # A key with several steps, mid-run
            await asyncio.sleep(2.5)  # let Undo's message fade
            await page.evaluate("document.getElementById('toast').className = 'toast'")
            await page.click(".key:has-text('Go live')")
            await page.wait_for_selector(".key.busy:has-text('waiting')")
            await asyncio.sleep(0.3)
            await page.screenshot(path=str(OUT / "steps.jpg"), type="jpeg", quality=82)
            await page.wait_for_selector(".key:not(.busy):has-text('4 steps')", timeout=8000)
            await asyncio.sleep(4.5)  # let its message fade
            await fake.set_scene("Gameplay")

            # Before you go live: a key that starts the stream, with the mic muted
            await fake.set_output("stream", False)
            await fake.set_muted(MIC, True)
            await fake.set_replay_buffer(False)
            await page.wait_for_selector("#mic.muted")
            await page.click(".key:has-text('Go live')")
            await page.wait_for_selector("#check.open", timeout=8000)
            await asyncio.sleep(0.5)
            await page.screenshot(path=str(OUT / "check.jpg"), type="jpeg", quality=82)
            await page.click("#check .sheet-close")
            await fake.set_muted(MIC, False)
            await fake.set_replay_buffer(True)
            await fake.set_output("stream", True)
            fake.stream_started -= 3723  # back to live for 1:02:03
            await fake.set_scene("Gameplay")
            await asyncio.sleep(2.5)

            # A vertical stream alongside: the Vertical page, live
            await hub.runner.run(Action("vertical.stream.start"), checked=True)
            await page.click("#pages button:has-text('Vertical')")
            await page.wait_for_selector("#vtally.live")
            await asyncio.sleep(2.5)  # its message fades; the clock ticks
            await page.screenshot(path=str(OUT / "vertical.jpg"), type="jpeg", quality=82)
            await page.click("#pages button:has-text('Main')")
            await asyncio.sleep(0.6)

            # Live chat: YouTube and Twitch in one list, the bar still there
            from project_control.core import chat as chat_module
            from project_control.core.chat import ChatMessage

            chat_module.TwitchChat.start = lambda self: None  # no internet here
            chat_module.YouTubeChat.start = lambda self: None
            await hub.set_chat("yourchannel", "https://youtu.be/abcDEF12345")
            hub.chat.twitch._set("live")  # as it shows once Twitch answers
            hub.chat.youtube._set("live")
            for name, color, text, platform in (
                ("Ravi", "", "first time here, love the stream!", "youtube"),
                ("meera_plays", "#FF7AB8", "that clutch was insane", "twitch"),
                ("Arjun", "", "what mic are you using?", "youtube"),
                ("nightowl", "", "gg", "twitch"),
                ("Kabir", "", "₹100 can you show your settings after this round?", "youtube"),
                ("Ishaan", "#BF5AF2", "hello from Pune 👋", "twitch"),
                ("Sana", "", "BRB scene looks clean", "youtube"),
            ):
                hub.chat._message(ChatMessage(name, text, color, 0, platform))
            await page.click("#pages .chat-tab")
            await page.wait_for_selector("#chat:not([hidden])")
            await asyncio.sleep(0.8)
            await page.screenshot(path=str(OUT / "chat.jpg"), type="jpeg", quality=82)
            await page.click("#pages button >> nth=0")
            await hub.set_chat("", "")
            await asyncio.sleep(0.4)

            # Audio: OBS's sound sources, as OBS has them
            await hub.set_volume("Desktop Audio", -8.4)
            await asyncio.sleep(0.3)
            await page.click("#pages button:has-text('Audio')")
            await asyncio.sleep(0.8)
            await page.screenshot(path=str(OUT / "audio.jpg"), type="jpeg", quality=82)
            await page.click("#pages button >> nth=0")
            await asyncio.sleep(0.4)

            # Scene pictures on scene keys (Look › Scene pictures › On)
            hub.previews.every = 0.05
            await page.click("#lookBtn")
            await page.wait_for_selector("#look.open")
            await page.click("[data-look='pictures'] [data-value='on']")
            await page.click("#look .sheet-close")
            await page.wait_for_selector(".key-pic:not([hidden])")
            await asyncio.sleep(1.5)
            await page.screenshot(path=str(OUT / "pictures.jpg"), type="jpeg", quality=82)
            await page.click("#lookBtn")
            await page.wait_for_selector("#look.open")
            await page.click("[data-look='pictures'] [data-value='off']")
            await page.click("#look .sheet-close")
            await asyncio.sleep(0.4)

            # The phone in Hindi (Look › Language)
            await page.click("#lookBtn")
            await page.wait_for_selector("#look.open")
            await page.click("[data-look='lang'] [data-value='hi']")
            await page.click("#look .sheet-close")
            await asyncio.sleep(0.8)
            await page.screenshot(path=str(OUT / "hindi.jpg"), type="jpeg", quality=82)
            await page.click("#lookBtn")
            await page.wait_for_selector("#look.open")
            await page.click("[data-look='lang'] [data-value='en']")
            await page.click("#look .sheet-close")
            await asyncio.sleep(0.4)

            # The sound board: a few of the person's own sounds (silent stand-in files)
            from project_control.core.sounds import SoundLibrary

            hub.use_sound_library(SoundLibrary(Path(tempfile.mkdtemp()) / "sounds"))
            for title in ("Air horn", "Drum roll", "Crowd cheer", "Sad trombone", "Laugh"):
                hub.sounds.add(title, "sound.wav", b"RIFF0000WAVEfmt ")
            hub.sounds_changed()
            await page.wait_for_selector("#pages button:has-text('Sounds')")
            await page.click("#pages button:has-text('Sounds')")
            await asyncio.sleep(0.8)
            await page.screenshot(path=str(OUT / "sounds.jpg"), type="jpeg", quality=82)
            await page.click("#pages button >> nth=0")
            await asyncio.sleep(0.4)

            # Look on this phone
            await page.click("#lookBtn")
            await page.wait_for_selector("#look.open")
            await asyncio.sleep(0.5)
            await page.screenshot(path=str(OUT / "look.jpg"), type="jpeg", quality=82)
            # The same deck as a list, and small keys, four across
            for size, name in (("list", "list.jpg"), ("s", "small.jpg")):
                await page.click(f"[data-look='size'] [data-value='{size}']")
                await page.click("#look .sheet-close")
                await asyncio.sleep(0.5)
                await page.screenshot(path=str(OUT / name), type="jpeg", quality=82)
                await page.click("#lookBtn")
                await page.wait_for_selector("#look.open")
            await page.click("[data-look='size'] [data-value='m']")
            await page.click("#look .sheet-close")
            await asyncio.sleep(0.4)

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
            await desk.add_init_script(SEEN)
            await desk.goto(server.app_url)
            await desk.wait_for_selector("#tallyText:has-text('Live')")
            await asyncio.sleep(0.6)
            await desk.screenshot(path=str(OUT / "app-home.jpg"), type="jpeg", quality=80)
            # "What will you use it for?", as a first run asks it
            everything = hub.settings
            hub.use_settings(replace(everything, profiles=everything.profiles[:1], welcomed=False))
            await desk.reload()
            await desk.wait_for_selector("#chooser:not([hidden])")
            await desk.click(".choice:has-text('Meetings')")
            await desk.click(".choice:has-text('Work')")
            await asyncio.sleep(0.4)
            await desk.screenshot(path=str(OUT / "app-chooser.jpg"), type="jpeg", quality=80)
            hub.use_settings(everything)
            await desk.reload()
            await desk.goto(server.app_url + "#phones")
            await desk.click("#showQr")
            await desk.wait_for_selector("#qr svg")
            await desk.screenshot(path=str(OUT / "app-phones.jpg"), type="jpeg", quality=80)
            await desk.goto(server.app_url + "#deck")
            await desk.click("#editToggle")
            await desk.wait_for_selector(".key.add")
            await desk.click("#deckKeys .key:has-text('Go live')")
            await asyncio.sleep(0.4)
            await desk.screenshot(path=str(OUT / "app-deck.jpg"), type="jpeg", quality=80)
            # The phone's bottom bar, under the keys, while editing
            await desk.click("#kDone")
            await desk.evaluate(
                "document.getElementById('barCard').scrollIntoView({block: 'center'})"
            )
            await asyncio.sleep(0.4)
            await desk.screenshot(path=str(OUT / "app-bar.jpg"), type="jpeg", quality=80)
            await desk.click("#editCancel")
            await desk.goto(server.app_url + "#sounds")
            await asyncio.sleep(0.6)
            await desk.screenshot(path=str(OUT / "app-sounds.jpg"), type="jpeg", quality=80)
            await desk.goto(server.app_url + "#settings")
            await asyncio.sleep(0.6)
            await desk.screenshot(path=str(OUT / "app-settings.jpg"), type="jpeg", quality=80)
            # The panel inside OBS: a narrow dock
            dock = await browser.new_page(
                viewport={"width": 320, "height": 520}, device_scale_factor=2
            )
            await dock.goto(server.dock_url)
            await asyncio.sleep(1.5)
            await dock.screenshot(path=str(OUT / "dock.jpg"), type="jpeg", quality=82)
            await dock.close()
            await desk.goto(server.app_url + "#micguard")
            await asyncio.sleep(1.2)
            await desk.screenshot(path=str(OUT / "app-micguard.jpg"), type="jpeg", quality=80)

            # Adding decks from a friend's file: the preview, before anything is added
            friends = export_decks(hub.settings, "Meetings")
            friends["decks"][0]["pages"][0]["keys"].append(
                {"label": "Notes", "action": {"do": "app", "path": "C:/Tools/notes.exe"}}
            )
            shared = Path(tempfile.mkdtemp()) / "Meetings deck.json"
            shared.write_text(json.dumps(friends), encoding="utf-8")
            await desk.goto(server.app_url + "#deck")
            await desk.reload()  # out of the editor
            await desk.wait_for_selector(".deck-chip.on")
            await desk.set_input_files("#importFile", str(shared))
            await desk.wait_for_selector("#importer:not([hidden])")
            await asyncio.sleep(0.4)
            await desk.screenshot(path=str(OUT / "app-import.jpg"), type="jpeg", quality=80)
            await desk.click("#importCancel")

            # The Work deck with OBS closed: no OBS words, no OBS buttons
            hub.use_profile("Work")
            hub.detach("OBS is closed. Open OBS and the deck comes back by itself.")
            await page.wait_for_selector("#tally:has-text('Connected')")
            await asyncio.sleep(2.5)  # let the toast fade
            await page.screenshot(path=str(OUT / "work.jpg"), type="jpeg", quality=82)
            await browser.close()
        await obs.close()
        await runner.cleanup()
    for name in SHOTS:
        print(f"{name}: {(OUT / name).stat().st_size // 1000} KB")


if __name__ == "__main__":
    asyncio.run(main())
