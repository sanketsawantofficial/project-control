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


# Tests start past the first-run tour and tips (they have tests of their own).
SEEN = "localStorage.setItem('deck.tourDone', '1'); localStorage.setItem('deck.tipsSeen', '1');"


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

    async def open_paired(self):
        phone = self.phones.add("Test phone")
        await self.page.goto(f"{self.base}/#p={phone.id}&s={phone.secret}")
        await self.page.wait_for_selector(".key")
        return phone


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
                await page.add_init_script(SEEN)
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
    keys = rig.page.locator("#track .key")
    assert await keys.count() == 6  # 5 scenes and Cam; Mic and Clip are on the bottom bar
    await rig.page.click(".key:has-text('Gameplay')")
    await until(lambda: rig.fake.current_scene == "Gameplay")
    await rig.page.wait_for_selector(".key.on:has-text('Gameplay')")
    assert "Showing" in await rig.page.inner_text(".key.on")
    assert "Switched to Gameplay" in await rig.page.inner_text("#toast")
    assert await rig.page.inner_text("#scene") == "Gameplay"


async def test_a_slow_answer_says_switching_then_what_obs_confirmed(rig: Rig):
    """Build guide 5: after 150 ms with no answer the key says what it's doing; the
    state it then shows comes from OBS, never from the tap."""
    await rig.open_paired()
    rig.fake.delay = 0.6
    await rig.page.click(".key:has-text('Gameplay')")
    await rig.page.wait_for_selector(".key[data-state='pending']:has-text('Switching…')")
    assert await rig.page.locator(".key.on:has-text('Gameplay')").count() == 0
    await rig.page.wait_for_selector(".key.on:has-text('Gameplay')", timeout=5000)
    assert await rig.page.locator("#track .key[data-state]").count() == 0


async def test_no_answer_says_didnt_work_and_why_then_what_obs_did(rig: Rig):
    await rig.open_paired()
    rig.fake.delay = 3.0  # OBS busy: it switches, but only after the laptop gave up
    await rig.page.click(".key:has-text('Gameplay')")
    await rig.page.wait_for_selector(
        "#track .key[data-state='failed']:has-text(\"Didn't work\")", timeout=4000
    )
    assert "didn't answer in time" in await rig.page.inner_text("#toast")
    rig.fake.delay = 0
    # 3 s later the key shows what OBS confirmed: it did switch in the end.
    await rig.page.wait_for_selector(".key.on:has-text('Gameplay')", timeout=8000)
    assert await rig.page.locator("#track .key[data-state]").count() == 0


async def test_a_dropped_link_says_waiting_for_pc_until_the_pc_is_back(rig: Rig):
    phone = await rig.open_paired()
    await rig.page.wait_for_selector(".key.on:has-text('Starting soon')")
    rig.server.close_phone(phone.id)
    waiting = "#track .key[data-state='nolink']:has-text('Waiting for PC')"
    await rig.page.wait_for_selector(waiting)
    assert await rig.page.locator(".key.on").count() == 0  # nothing claimed without the PC
    assert await rig.page.locator(waiting).first.is_disabled()
    assert await rig.page.locator("#levels").is_hidden()  # no confirmed levels either
    assert "Reconnecting" in await rig.page.inner_text("#tally")
    await rig.page.click("#panic")  # can't reach the PC: say so, and the way that works
    assert "Ctrl+Alt+P" in await rig.page.inner_text("#toast")
    # The page reconnects by itself; the PC sends the deck and what OBS confirmed again.
    await rig.page.wait_for_selector("#track .key[data-state='nolink']", state="detached")
    await rig.page.wait_for_selector(".key.on:has-text('Starting soon')")


async def test_the_live_strip_says_live_scene_and_mic_in_one_look(rig: Rig):
    await rig.open_paired()
    await rig.page.wait_for_selector("#strip[data-live='off']")
    assert await rig.page.inner_text("#stripBig") == "Starting soon"  # off air: the scene
    assert "Mic on" in await rig.page.inner_text("#stripSub")
    await rig.fake.set_output("stream", True)
    await rig.fake.set_muted(MIC, True)
    await rig.page.wait_for_selector("#strip[data-live='on']")
    await rig.page.wait_for_selector("#stripSub:has-text('Mic muted')")
    assert await rig.page.locator("body.on-air").count() == 1  # the red line along the top
    assert ":" in await rig.page.inner_text("#stripBig")  # the time on air
    said = await rig.page.inner_text("#stripSay")  # for a screen reader, without the clock
    assert "Live" in said and "Starting soon" in said and ":" not in said.replace(". ", "")


async def test_levels_set_the_desktop_volume_and_mute_from_the_phone(rig: Rig):
    await rig.open_paired()
    row = ".level:has-text('Desktop')"
    await rig.page.wait_for_selector(row)
    assert await rig.page.inner_text(f"{row} .level-value") == "100%"
    await rig.page.evaluate(
        "(function () { var s = document.querySelectorAll('.level input')[1];"
        " s.value = '50'; s.dispatchEvent(new Event('input', {bubbles: true}));"
        " s.dispatchEvent(new Event('change', {bubbles: true})); })()"
    )
    await until(lambda: round(rig.fake.volumes["Desktop Audio"], 1) == -18.7)
    await rig.page.click(f"{row} .level-mute")
    await until(lambda: rig.fake.muted["Desktop Audio"])
    await rig.page.wait_for_selector(f"{row}.muted:has-text('Muted')")
    label = await rig.page.get_attribute(f"{row} .level-mute", "aria-label")
    assert label == "Unmute desktop audio"


async def test_a_small_phone_keeps_levels_in_a_sheet(rig: Rig):
    await rig.page.set_viewport_size({"width": 360, "height": 640})
    await rig.open_paired()
    assert await rig.page.get_attribute("html", "data-size") == "small"
    await rig.page.wait_for_selector("#levelsBtn")
    assert await rig.page.locator("#levelsSheet").is_hidden()
    await rig.page.click("#levelsBtn")
    await rig.page.wait_for_selector("#levelsSheet .level:has-text('Mic')")
    keys = await rig.page.evaluate(
        "[].map.call(document.querySelectorAll('#track .key'), function (k) {"
        " return k.getBoundingClientRect().height; })"
    )
    assert min(keys) >= 96  # keys stay at least 96 px tall at Medium


async def test_the_scene_viewers_see_says_on_air_only_while_live(rig: Rig):
    await rig.open_paired()
    await rig.fake.set_scene("Gameplay")
    await rig.page.wait_for_selector(".key.on:has-text('Gameplay')")
    assert "Showing" in await rig.page.inner_text(".key.on")
    await rig.fake.set_output("stream", True)
    await rig.page.wait_for_selector(".key.air:has-text('Gameplay')")
    assert "On air" in await rig.page.inner_text(".key.air")
    assert await rig.page.locator(".key.on:has-text('Gameplay')").count() == 0
    await rig.fake.set_output("stream", False)
    await rig.page.wait_for_selector(".key.on:has-text('Gameplay')")


async def test_every_switch_says_on_or_off_in_words(rig: Rig):
    await rig.open_paired()
    await rig.page.click("#lookBtn")
    pairs = await rig.page.eval_on_selector_all(
        "#look .toggle",
        "els => els.map(b => [b.getAttribute('aria-checked'),"
        " b.previousElementSibling.textContent])",
    )
    assert len(pairs) == 4
    for checked, word in pairs:
        assert word == ("On" if checked == "true" else "Off")
    buzz = rig.page.locator("[data-switch='buzz']")
    before = await buzz.get_attribute("aria-checked")
    await buzz.click()
    after_word = await rig.page.eval_on_selector(
        "[data-switch='buzz']", "b => b.previousElementSibling.textContent"
    )
    assert after_word == ("Off" if before == "true" else "On")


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
    # The live strip says it, in the laptop's words; no banner over the keys
    await rig.page.wait_for_selector("#strip[data-live='closed']:has-text('OBS closed')")
    assert "OBS is closed" in await rig.page.inner_text("#tally")
    assert await rig.page.locator("#banner").is_hidden()
    assert await rig.page.locator(".key[disabled]").count() == 7  # 6 keys and Clip on the bar
    obs = ObsClient(rig.fake.host, rig.fake.port)
    await obs.connect()
    await rig.hub.attach(obs)
    await rig.page.wait_for_selector("#strip[data-live='off']")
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
    assert await rig.page.locator(".key img:not(.key-pic)").count() == 0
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


# Decks for every use: swipe pages, switch decks, hold keys, no OBS talk without OBS keys


def _work_settings(base):
    """The OBS deck plus a Meetings deck (no OBS keys) with two pages."""
    from dataclasses import replace

    from project_control.core.settings import Action, Key, Page, Profile

    meetings = Profile(
        "Meetings",
        (
            Page(
                "Teams",
                (
                    Key("Mute", Action("teams.mute")),
                    Key("Leave", Action("teams.leave")),
                ),
            ),
            Page("Zoom", (Key("Raise hand", Action("zoom.hand")),)),
        ),
    )
    streaming = replace(base.profile, name="Streaming")
    return replace(base, profiles=(streaming, meetings), active=0)


async def test_the_deck_chip_switches_decks_on_the_laptop(rig: Rig):
    rig.hub.use_settings(_work_settings(rig.hub.settings))
    await rig.open_paired()
    chip = rig.page.locator("#deckChip")
    await chip.wait_for()
    assert await chip.inner_text() == "Streaming"
    await chip.click()
    await rig.page.wait_for_selector("#sheet.open")
    assert "In use" in await rig.page.inner_text("#sheetList button[aria-current]")
    await rig.page.click("#sheetList button:has-text('Meetings')")
    await until(lambda: rig.hub.settings.profile.name == "Meetings")
    await rig.page.wait_for_selector(".key:has-text('Raise hand')", state="attached")
    assert await rig.page.inner_text("#deckName") == "Meetings"
    await rig.page.wait_for_selector("#sheet", state="hidden")


async def test_pages_follow_tabs_and_swipes(rig: Rig):
    settings = _work_settings(rig.hub.settings)
    from dataclasses import replace

    rig.hub.use_settings(replace(settings, active=1))
    await rig.open_paired()
    await rig.page.wait_for_selector("#pages button[aria-current='page']:has-text('Teams')")
    await rig.page.click("#pages button:has-text('Zoom')")
    await rig.page.wait_for_selector("#pages button[aria-current='page']:has-text('Zoom')")
    # Let the slide finish (the page's CSP rules out wait_for_function's eval).
    track = "document.getElementById('track')"
    for _ in range(100):
        if await rig.page.evaluate(f"{track}.scrollLeft >= {track}.clientWidth - 1"):
            break
        await asyncio.sleep(0.02)
    # A swipe back: the track scrolls a page width; the tabs follow it.
    await rig.page.evaluate("document.getElementById('track').scrollTo({left: 0})")
    await rig.page.wait_for_selector("#pages button[aria-current='page']:has-text('Teams')")


async def test_a_deck_without_obs_keys_never_talks_about_obs(rig: Rig):
    from dataclasses import replace

    rig.hub.use_settings(replace(_work_settings(rig.hub.settings), active=1))
    rig.hub.detach("OBS is closed. Open OBS and the deck comes back by itself.")
    await rig.open_paired()
    await rig.page.wait_for_selector(".key:has-text('Mute')")
    # No strip, no banner, no bar: nothing about OBS on a deck that doesn't use it
    assert await rig.page.locator("#strip").is_hidden()
    assert await rig.page.locator("#banner").is_hidden()
    assert await rig.page.locator("#bar").is_hidden()
    assert await rig.page.locator(".key[disabled]").count() == 0
    await rig.page.click(".key:has-text('Mute')")
    await until(lambda: ("hotkey", "ctrl+shift+m") in rig.hub.laptop.calls)
    assert ("focus_app", "ms-teams.exe,teams.exe") in rig.hub.laptop.calls


async def test_leave_call_must_be_held(rig: Rig):
    from dataclasses import replace

    rig.hub.use_settings(replace(_work_settings(rig.hub.settings), active=1))
    await rig.open_paired()
    leave = rig.page.locator(".key:has-text('Leave')")
    assert "Hold to use" in await leave.inner_text()
    await leave.click()  # a tap does nothing but explain
    await rig.page.wait_for_selector("#toast.show:has-text('Keep your finger')")
    assert ("hotkey", "ctrl+shift+h") not in rig.hub.laptop.calls
    await leave.click(delay=1700)  # held down past the bar
    await until(lambda: ("hotkey", "ctrl+shift+h") in rig.hub.laptop.calls)


async def test_a_key_held_while_the_deck_changes_is_never_pressed(rig: Rig):
    from dataclasses import replace

    rig.hub.use_settings(replace(_work_settings(rig.hub.settings), active=1))
    await rig.open_paired()
    leave = rig.page.locator(".key:has-text('Leave')")
    box = await leave.bounding_box()
    await rig.page.mouse.move(box["x"] + 20, box["y"] + 20)
    await rig.page.mouse.down()
    rig.hub.use_profile("Streaming")  # another phone switches decks mid-hold
    await asyncio.sleep(1.8)
    await rig.page.mouse.up()
    await rig.page.wait_for_selector("#toast.show:has-text('deck changed')")
    assert not [call for call in rig.hub.laptop.calls if call[0] == "hotkey"]


async def test_a_key_with_steps_says_which_step_is_running(rig: Rig):
    from dataclasses import replace

    from project_control.core.settings import Action, Key

    go_live = Key(
        "Go live",
        Action("scene", {"name": "Starting soon"}),
        then=(Action("wait", {"seconds": "1.5"}), Action("record.start")),
    )
    settings = rig.hub.settings
    rig.hub.use_settings(settings.with_pages((replace(settings.pages[0], keys=(go_live,)),)))
    await rig.open_paired()
    key = rig.page.locator(".key:has-text('Go live')")
    assert "3 steps" in await key.inner_text()
    await key.click()
    await rig.page.wait_for_selector(".key[data-state='step']:has-text('Step 2 of 3 · waiting')")
    assert rig.fake.current_scene == "Starting soon" and not rig.fake.recording
    await rig.page.wait_for_selector("#toast.show:has-text('Go live: done')", timeout=5000)
    assert rig.fake.recording
    assert await rig.page.locator("#toast:has-text('Still trying')").count() == 0
    await rig.page.wait_for_selector(".key:not([data-state]):has-text('3 steps')")


def _with_folder(settings):
    from dataclasses import replace

    from project_control.core.settings import Action, Key, Page

    sounds = Key.folder_of(
        "Sounds",
        (
            Page("Sounds", (Key("Lock", Action("lock")), Key("Copy", Action("work.copy")))),
            Page("More", (Key("Paste", Action("work.paste")),)),
        ),
    )
    main = settings.pages[0]
    return settings.with_pages((replace(main, keys=(*main.keys, sounds)),))


async def test_a_folder_opens_on_the_phone_and_back_closes_it(rig: Rig):
    rig.hub.use_settings(_with_folder(rig.hub.settings))
    await rig.open_paired()
    folder = rig.page.locator(".key.folder:has-text('Sounds')")
    assert "3 keys" in await folder.inner_text()
    await folder.click()
    await rig.page.wait_for_selector(".key.back:has-text('Out of Sounds')")
    assert await rig.page.locator(".key:has-text('Gameplay')").count() == 0
    assert await rig.page.inner_text("#pages button[aria-current='page']") == "Sounds"
    await rig.page.click(".key:has-text('Lock')")
    await until(lambda: ("lock", "") in rig.hub.laptop.calls)
    # The phone's own Back (here the browser's) closes the folder, like the Back key.
    await rig.page.go_back()
    await rig.page.wait_for_selector(".key:has-text('Gameplay')")
    await folder.click()
    await rig.page.wait_for_selector(".key.back")
    await rig.page.click(".key.back")
    await rig.page.wait_for_selector(".key.folder:has-text('Sounds')")
    # Asked by the Android app's Back button: nothing open, so nothing to close.
    assert await rig.page.evaluate("window.deckBack()") is False


async def test_a_folder_stays_open_when_the_deck_changes_around_it(rig: Rig):
    rig.hub.use_settings(_with_folder(rig.hub.settings))
    await rig.open_paired()
    await rig.page.click(".key.folder")
    await rig.page.wait_for_selector(".key.back")
    rig.hub.use_settings(rig.hub.settings)  # e.g. Mic Guard changed on the laptop
    await asyncio.sleep(0.3)
    assert await rig.page.locator(".key.back").count() >= 1
    rig.hub.use_settings(rig.hub.settings.with_pages(rig.hub.settings.pages))
    from dataclasses import replace

    main = rig.hub.settings.pages[0]
    rig.hub.use_settings(rig.hub.settings.with_pages((replace(main, keys=main.keys[:-1]),)))
    await rig.page.wait_for_selector(".key:has-text('Gameplay')")  # the folder went: out


async def test_the_look_on_this_phone_is_chosen_and_kept(rig: Rig):
    await rig.open_paired()
    await rig.page.click("#lookBtn")
    await rig.page.wait_for_selector("#look.open")
    await rig.page.click("[data-look='size'] [data-value='s']")
    await rig.page.click("[data-look='hand'] [data-value='left']")
    await rig.page.click("[data-look='text'] [data-value='big']")
    await rig.page.click("[data-switch='contrast']")
    classes = await rig.page.get_attribute("body", "class")
    assert {"size-s", "hand-left", "text-big", "contrast"} <= set(classes.split())
    bar = "getComputedStyle(document.getElementById('bar')).flexDirection"
    direction = await rig.page.evaluate(bar)
    assert direction == "row-reverse"  # Panic on the left
    columns = await rig.page.evaluate(
        "getComputedStyle(document.querySelector('.keys')).gridTemplateColumns.split(' ').length"
    )
    assert columns == 4  # Small: four across
    await rig.page.reload()
    await rig.page.wait_for_selector(".key")
    classes = await rig.page.get_attribute("body", "class")
    assert {"size-s", "hand-left", "text-big", "contrast"} <= set(classes.split())


async def test_keys_come_large_medium_small_or_as_a_list(rig: Rig):
    await rig.open_paired()
    count = (
        "getComputedStyle(document.querySelector('.keys')).gridTemplateColumns.split(' ').length"
    )
    assert await rig.page.evaluate(count) == 3  # Medium, from the start
    await rig.page.click("#lookBtn")
    await rig.page.wait_for_selector("#look.open")
    for size, columns in (("l", 2), ("s", 4), ("list", 1), ("m", 3)):
        await rig.page.click(f"[data-look='size'] [data-value='{size}']")
        assert await rig.page.evaluate(count) == columns, size
    await rig.page.click("[data-look='size'] [data-value='list']")
    tallest_tap = await rig.page.evaluate(
        "Math.min.apply(null, [].map.call(document.querySelectorAll('.key'),"
        " function (k) { return k.getBoundingClientRect().height; }))"
    )
    assert tallest_tap >= 56  # a list row is still an easy tap


async def test_a_key_shows_its_colour(rig: Rig):
    from dataclasses import replace

    settings = rig.hub.settings
    main = settings.pages[0]
    coloured = (main.keys[0], replace(main.keys[1], color="orange"), *main.keys[2:])
    rig.hub.use_settings(settings.with_pages((replace(main, keys=coloured),)))
    await rig.open_paired()
    assert await rig.page.get_attribute(".key >> nth=1", "data-color") == "orange"
    line = "getComputedStyle(document.querySelectorAll('.key')[{}], '::before').backgroundColor"
    assert await rig.page.evaluate(line.format(1)) == "rgb(255, 162, 102)"  # tangerine
    # A lit key's line says its state instead: the scene on screen is green (Showing)
    assert await rig.page.evaluate(line.format(0)) == "rgb(51, 192, 138)"


async def test_before_going_live_the_phone_shows_what_to_fix(rig: Rig):
    from dataclasses import replace

    from project_control.core.settings import Action, Key

    settings = rig.hub.settings
    main = settings.pages[0]
    go = Key("Start stream", Action("stream.start"))
    rig.hub.use_settings(settings.with_pages((replace(main, keys=(go, *main.keys)),)))
    await rig.fake.set_muted(MIC, True)
    await rig.open_paired()
    await rig.page.click(".key:has-text('Start stream')")
    await rig.page.wait_for_selector("#check.open")
    assert "Your mic is muted." in await rig.page.inner_text("#checkList")
    assert await rig.page.inner_text("#goLive") == "Go live anyway"
    assert not rig.fake.streaming
    await rig.page.click("#checkList button:has-text('Unmute')")
    await rig.page.wait_for_selector("#checkAll:not([hidden])")
    assert not rig.fake.muted[MIC]
    assert await rig.page.inner_text("#goLive") == "Go live"
    await rig.page.click("#goLive")
    await until(lambda: rig.fake.streaming)
    await rig.page.wait_for_selector("#check", state="hidden")


async def test_the_phone_says_when_the_laptop_switched_decks_by_itself(rig: Rig):
    from project_control.core.actions import Outcome

    await rig.open_paired()
    rig.hub._say(Outcome(True, "Meetings deck: Zoom is in front"))
    await rig.page.wait_for_selector("#toast.show:has-text('Zoom is in front')")


async def test_a_new_phone_is_shown_how_the_deck_works_once(rig: Rig):
    await rig.page.add_init_script("localStorage.removeItem('deck.tipsSeen')")
    phone = rig.phones.add("New phone")
    await rig.page.goto(f"{rig.base}/#p={phone.id}&s={phone.secret}")
    await rig.page.wait_for_selector("#tips.open")
    words = await rig.page.inner_text("#tipsList")
    assert "Panic" in words and "Hold" in words
    await rig.page.click("#tips .sheet-close")
    await rig.page.wait_for_selector("#tips", state="hidden")
    assert await rig.page.evaluate("localStorage.getItem('deck.tipsSeen')") == "1"


async def test_a_camera_scan_on_android_offers_the_app_first(rig: Rig):
    browser = rig.page.context.browser
    android = await browser.new_page(
        user_agent="Mozilla/5.0 (Linux; Android 10; ASUS_X00TD) AppleWebKit/537.36 "
        "(KHTML, like Gecko) Chrome/95.0.4638.74 Mobile Safari/537.36"
    )
    phone = rig.phones.add("Camera phone")
    await android.goto(f"{rig.base}/#p={phone.id}&s={phone.secret}")
    await android.wait_for_selector("#appOffer:not([hidden])")
    link = await android.get_attribute("#openApp", "href")
    host = rig.base.removeprefix("http://")
    assert link.startswith(
        f"intent://{host}/#Intent;scheme=deckpair;package=dev.projectcontrol.deck;"
    )
    assert f"S.pairing=p%3D{phone.id}%26s%3D" in link
    assert "S.browser_fallback_url=http%3A%2F%2F" in link and "web%3D1" in link
    # Nothing connects until the person chooses: the app, or the browser.
    assert rig.server._sockets == {} or phone.id not in rig.server._sockets
    await android.click("#useBrowser")
    await android.wait_for_selector(".key")  # paired in the browser after all
    assert "#" not in android.url  # the secret leaves the address bar, as always
    await android.close()


async def test_a_laptop_browser_never_offers_the_app(rig: Rig):
    await rig.open_paired()
    assert await rig.page.locator("#appOffer").is_hidden()


async def test_an_android_browser_names_itself_on_the_laptop(rig: Rig):
    browser = rig.page.context.browser
    context = await browser.new_context(
        user_agent="Mozilla/5.0 (Linux; Android 10; ASUS_X00TD) AppleWebKit/537.36 "
        "(KHTML, like Gecko) Chrome/95.0.4638.74 Mobile Safari/537.36"
    )
    await context.add_init_script(SEEN)
    android = await context.new_page()
    phone = rig.phones.add("Phone")
    # From the app's own scanner the address carries web=1 already, or the person chose
    # the browser: either way, no offer.
    await android.goto(f"{rig.base}/?web=1#p={phone.id}&s={phone.secret}")
    await android.wait_for_selector(".key")
    await until(lambda: rig.phones.all()[-1].name == "ASUS_X00TD")
    await context.close()


async def test_clip_sits_on_the_bottom_bar_and_saves_a_clip(rig: Rig):
    await rig.open_paired()
    bar = await rig.page.eval_on_selector_all(
        "#bar > button", "els => els.map(e => e.textContent.trim())"
    )
    assert bar[0].startswith("Mic") and bar[1].startswith("Clip")
    assert bar[-2:] == ["Undo", "Panic"]
    assert await rig.page.locator("#track .key:has-text('Mic')").count() == 0  # no Mic tile
    await rig.page.click("#bar .key.pin:has-text('Clip')")
    await until(lambda: rig.fake.replays_saved == 1)


async def test_live_chat_is_the_last_page_to_swipe_to(rig: Rig, monkeypatch):
    from project_control.core import chat as chat_module
    from project_control.core.chat import ChatMessage

    monkeypatch.setattr(chat_module.TwitchChat, "start", lambda self: None)  # no internet
    monkeypatch.setattr(chat_module.YouTubeChat, "start", lambda self: None)

    async def live_page(url):
        return '<script>{"videoId":"abcDEF12345","isLive":true}</script>'

    rig.hub.chat.fetch = live_page
    assert (await rig.hub.set_chat("sanketplays", "@SanketPlays")).ok
    await rig.open_paired()
    await rig.page.wait_for_selector("#pages .chat-tab")
    feed = rig.hub.chat
    for n in range(30):
        feed._message(ChatMessage(f"viewer{n}", f"<b>hi</b> {n}", "#1E90FF"))
    await rig.page.wait_for_selector("#chatBadge:not([hidden])")  # counted on the keys
    await rig.page.click("#pages .chat-tab")
    await rig.page.wait_for_selector("#chatBadge", state="hidden")
    assert await rig.page.locator("#chatList li").count() == 30
    assert await rig.page.locator("#chatList b:has-text('hi')").count() == 0  # never HTML
    at_end = (
        "(() => { const l = document.getElementById('chatList');"
        " return l.scrollHeight - l.scrollTop - l.clientHeight < 48; })()"
    )
    await rig.page.wait_for_timeout(400)
    assert await rig.page.evaluate(at_end)
    reading_back = (
        "(() => { const l = document.getElementById('chatList');"
        " l.style.scrollBehavior = 'auto'; l.scrollTop = 0; })()"
    )
    await rig.page.evaluate(reading_back)  # the person scrolled up to read
    feed._message(ChatMessage("late", "new one"))
    await rig.page.wait_for_selector("#chatNew:not([hidden])")
    await rig.page.click("#chatNew")
    await rig.page.wait_for_selector("#chatNew", state="hidden")
    # YouTube chat in the same list once the laptop found the stream; each line says where
    await rig.page.wait_for_function(
        "document.getElementById('chatStatus').textContent.includes('YouTube')"
    )
    feed._message(ChatMessage("Ravi", "from youtube", "", 0, "youtube"))
    line = rig.page.locator("#chatList li.from-youtube")
    await line.wait_for()
    assert (await line.locator(".chat-from").inner_text()) == "YT"
    assert await rig.page.locator("#chatList iframe, iframe").count() == 0
    assert not await rig.page.is_hidden("#chatYoutube")  # the way round stays
    await rig.page.click("#pages button >> nth=0")  # back to the keys
    await rig.hub.chat.stop()


async def test_themes_and_your_name_on_the_phone(rig: Rig):
    rig.hub.set_me("Sanket", "pink")
    await rig.open_paired()
    await rig.page.wait_for_selector("#lookBtn.me-btn:has-text('S')")
    await rig.page.click("#lookBtn")
    await rig.page.wait_for_selector("#look.open")
    assert await rig.page.inner_text("#meHello") == "Hi, Sanket"
    for theme in ("light", "midnight", "sunset", "forest"):
        await rig.page.click(f"[data-look='theme'] [data-value='{theme}']")
        assert f"theme-{theme}" in await rig.page.get_attribute("body", "class")
    await rig.page.click("[data-look='theme'] [data-value='dark']")
    classes = await rig.page.get_attribute("body", "class")
    assert "theme-" not in classes


async def test_the_sounds_page_plays_a_sound_from_the_phone(rig: Rig, tmp_path):
    from project_control.core.sounds import SOURCE_NAME, SoundLibrary

    rig.hub.use_sound_library(SoundLibrary(tmp_path / "sounds"))
    rig.hub.sounds.add("Horn", "horn.mp3", b"ID3")
    await rig.open_paired()
    await rig.page.wait_for_selector("#pages button:has-text('Sounds')")
    await rig.page.click("#pages button:has-text('Sounds')")
    await rig.page.click(".sound-key:has-text('Horn')")
    await until(lambda: any(action[0] == SOURCE_NAME for action in rig.fake.media_actions))
    await rig.page.wait_for_selector("#toast:has-text('Playing Horn')")


async def test_icons_only_bar_and_a_home_screen_icon(rig: Rig):
    await rig.open_paired()
    await rig.page.click("#lookBtn")
    await rig.page.wait_for_selector("#look.open")
    await rig.page.click("[data-look='barText'] [data-value='icons']")
    assert "bar-icons" in await rig.page.get_attribute("body", "class")
    width = await rig.page.evaluate(
        "document.querySelector('#panic .bar-label').getBoundingClientRect().width"
    )
    assert width <= 1  # hidden from sight, still read out
    manifest = await rig.page.evaluate("fetch('/manifest.webmanifest').then(r => r.json())")
    assert manifest["display"] == "standalone" and manifest["icons"][0]["src"] == "/icon-192.png"


async def test_scene_pictures_are_off_until_turned_on_in_look(rig: Rig):
    rig.hub.previews.every = 0.05
    await rig.open_paired()
    await rig.page.wait_for_selector(".key.on")
    await asyncio.sleep(0.3)
    assert rig.fake.screenshots == []  # off: the laptop never asks OBS
    assert await rig.page.locator(".key-pic:not([hidden])").count() == 0
    await rig.page.click("#lookBtn")
    await rig.page.click("[data-switch='pictures']")
    await rig.page.click("#look .sheet-close")
    await rig.page.wait_for_selector(".key-pic:not([hidden])")
    src = await rig.page.get_attribute(".key-pic:not([hidden])", "src")
    assert src.startswith("data:image/png;base64,")
    await rig.page.click("#lookBtn")
    await rig.page.click("[data-switch='pictures']")
    await rig.page.wait_for_selector(".key-pic:not([hidden])", state="detached")
    await until(lambda: not rig.hub.previews.wanted)
    await rig.hub.previews.stop()


async def test_two_phones_two_jobs_chat_only_then_everything(rig: Rig, monkeypatch):
    from project_control.core import chat as chat_module

    monkeypatch.setattr(chat_module.TwitchChat, "start", lambda self: None)  # no internet
    assert (await rig.hub.set_chat("sanketplays", "")).ok
    await rig.open_paired()
    await rig.page.wait_for_selector("#pages .chat-tab")
    await rig.page.click("#lookBtn")
    await rig.page.click("[data-look='job'] [data-value='chat']")
    await rig.page.click("#look .sheet-close")
    await rig.page.wait_for_selector("#chat:not([hidden])")
    assert await rig.page.locator("#track .page").count() == 1  # chat, and nothing else
    assert await rig.page.is_visible("#panic")  # safety stays on every phone
    await rig.page.click("#lookBtn")
    await rig.page.click("[data-look='job'] [data-value='all']")
    await rig.page.click("#look .sheet-close")
    await rig.page.wait_for_selector(".key.on")
    await rig.hub.chat.stop()


async def test_hindi_on_the_phone_and_back_to_english(rig: Rig):
    await rig.open_paired()
    await rig.page.wait_for_selector("#panic")
    await rig.page.click("#lookBtn")
    await rig.page.click("[data-look='lang'] [data-value='hi']")
    assert await rig.page.get_attribute("html", "lang") == "hi"
    await rig.page.click("#look .sheet-close")
    await rig.page.wait_for_selector("#panic:has-text('पैनिक')")
    await rig.page.wait_for_selector("#undo:has-text('वापस')")
    # what app.js writes later is swapped too: OBS confirms the mic muted
    await rig.fake.set_muted(MIC, True)
    await rig.page.wait_for_selector("#mic:has-text('माइक बंद')")
    # the person's own words never change
    labels = await rig.page.locator(".key .label").all_inner_texts()
    assert labels and all(not any("ऀ" <= ch <= "ॿ" for ch in t) for t in labels)
    await rig.page.click("#lookBtn")
    await rig.page.click("[data-look='lang'] [data-value='en']")
    await rig.page.click("#look .sheet-close")
    await rig.page.wait_for_selector("#panic:has-text('Panic')")
    await rig.page.wait_for_selector("#mic:has-text('Mic muted')")


async def test_the_deck_places_and_hides_chat_among_its_pages(rig: Rig, monkeypatch):
    from project_control.core import chat as chat_module

    monkeypatch.setattr(chat_module.TwitchChat, "start", lambda self: None)  # no internet
    assert (await rig.hub.set_chat("sanketplays", "")).ok
    await rig.open_paired()
    await rig.page.wait_for_selector("#pages .chat-tab")
    names = await rig.page.locator("#pages button").all_inner_texts()
    assert names[-1].strip() == "Chat"  # usually last
    assert rig.hub.set_tabs(["chat", "page"], []).ok  # moved to the front
    await rig.page.wait_for_function(
        "document.querySelector('#pages button').classList.contains('chat-tab')"
    )
    assert rig.hub.set_tabs(["chat", "page"], ["chat"]).ok  # hidden on this deck
    await rig.page.wait_for_selector("#pages .chat-tab", state="detached")
