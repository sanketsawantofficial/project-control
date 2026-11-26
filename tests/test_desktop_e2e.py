"""The laptop app window, end to end in a headless Chromium, against the stand-in OBS."""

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


# Tests start past the first-run tour and tips (they have tests of their own).
SEEN = "localStorage.setItem('deck.tourDone', '1'); localStorage.setItem('deck.tipsSeen', '1');"


def free_port() -> int:
    with socket.socket() as probe:
        probe.bind(("127.0.0.1", 0))
        return probe.getsockname()[1]


# The app asks in its own dialogs (never the browser's box): these tests answer every one
# "yes", and type "Music" where a name is asked.
ANSWER_DIALOGS = """
new MutationObserver(function () {
  var box = document.querySelector('.dialog-scrim .dialog');
  if (!box || box.dataset.answered) { return; }
  box.dataset.answered = '1';
  setTimeout(function () {
    var field = box.querySelector('input');
    if (field) { field.value = 'Music'; }
    box.querySelector('[data-ok]').click();
  }, 30);
}).observe(document, {childList: true, subtree: true});
"""


@pytest.fixture
async def window(tmp_path):
    from project_control.app import EVENTS
    from project_control.core.settings import save

    async with FakeObs() as fake:
        saved = []
        from dataclasses import replace

        # Already past "What will you use it for?"; the tests at the end ask it.
        start = replace(
            build_deck(fake.scenes, mic=MIC, camera="Webcam", replay=True), welcomed=True
        )
        hub = Hub(
            start,
            FakeLaptop(),
            save=lambda s: (saved.append(s), save(tmp_path / "settings.json", s)),
        )
        server = Server(hub, PairedPhones(tmp_path / "phones.json"))
        server.quit_app = lambda: setattr(hub, "quit_asked", True)  # instead of stopping
        from project_control.core.sounds import SoundLibrary

        hub.use_sound_library(SoundLibrary(tmp_path / "sounds"))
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
                await page.add_init_script(SEEN)
                page.on("dialog", lambda dialog: dialog.accept("Music"))
                await page.add_init_script(ANSWER_DIALOGS)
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


# Decks for each use


async def _ask_again(page, hub) -> None:
    """Start as a first run: the question hasn't been answered yet."""
    from dataclasses import replace

    hub.use_settings(replace(hub.settings, welcomed=False))
    await page.reload()
    await page.wait_for_selector("#chooser:not([hidden])")


async def test_first_run_asks_what_it_is_for(window):
    page, fake, hub, saved = window
    await _ask_again(page, hub)
    assert await page.inner_text("#chooserTitle") == "What will you use it for?"
    streaming = page.locator(".choice:has-text('Streaming')")
    assert await streaming.is_disabled()  # the deck built from OBS is already there
    assert "Set up already" in await streaming.inner_text()
    await page.click(".choice:has-text('Meetings')")
    await page.click(".choice:has-text('Work')")
    assert await page.inner_text("#chooserGo") == "Set up 2 decks"
    await page.click("#chooserGo")
    await page.wait_for_selector("#chooser", state="hidden")
    names = [profile.name for profile in hub.settings.profiles]
    assert names == ["Streaming", "Meetings", "Work"]
    assert hub.settings.profile.name == "Meetings" and hub.settings.welcomed
    await page.wait_for_selector("#page-deck:not([hidden]) .deck-chip.on:has-text('Meetings')")
    assert await page.locator(".deck-chip").count() == 3


async def test_skip_is_remembered(window):
    page, fake, hub, saved = window
    await _ask_again(page, hub)
    await page.click("#chooserSkip")
    await page.wait_for_selector("#chooser", state="hidden")
    await until(lambda: hub.settings.welcomed)
    await page.reload()
    await page.wait_for_selector("#tallyText:has-text('Off air')")
    assert await page.locator("#chooser").is_hidden()


async def test_switch_rename_and_remove_decks(window):
    page, fake, hub, saved = window
    await page.goto(page.url.split("#")[0] + "#deck")
    await page.click("#deckAdd")
    await page.wait_for_selector("#chooser:not([hidden])")
    assert await page.inner_text("#chooserTitle") == "Add a deck"
    await page.click(".choice:has-text('Presenting')")
    await page.click("#chooserGo")
    await page.wait_for_selector(".deck-chip.on:has-text('Presenting')")
    await page.click(".deck-chip:has-text('Streaming')")
    await until(lambda: hub.settings.profile.name == "Streaming")
    await page.wait_for_selector(".deck-chip.on:has-text('Streaming')")
    # The fixture answers every prompt with "Music" and every "Are you sure?" with yes.
    await page.click(".deck-chip:has-text('Presenting')")
    await page.wait_for_selector(".deck-chip.on:has-text('Presenting')")
    await page.click("#deckRename")
    await page.wait_for_selector(".deck-chip.on:has-text('Music')")
    await page.click("#deckRemove")
    await until(lambda: [p.name for p in hub.settings.profiles] == ["Streaming"])
    await page.wait_for_selector("#deckRemove", state="hidden")  # the last deck stays


async def test_a_deck_without_obs_keys_needs_no_obs(window):
    page, fake, hub, saved = window
    await hub.add_templates(["meetings"])
    hub.detach("OBS is closed. Open OBS and the deck comes back by itself.")
    await page.wait_for_selector("#readyCard:not([hidden])")
    assert "Meetings deck" in await page.inner_text("#readyText")
    assert await page.inner_text("#connText") == "Ready"
    assert await page.locator("#statusCard").is_hidden()


async def until(check, timeout: float = 3.0) -> None:
    import asyncio

    deadline = asyncio.get_running_loop().time() + timeout
    while not check():
        if asyncio.get_running_loop().time() > deadline:
            raise AssertionError("timed out waiting")
        await asyncio.sleep(0.02)


async def test_make_a_key_with_several_steps(window):
    page, fake, hub, saved = window
    await page.goto(page.url.split("#")[0] + "#deck")
    await page.click("#editToggle")
    await page.wait_for_selector(".key.add")
    await page.click("#deckKeys .key >> nth=0")  # Starting soon
    await page.click("#kMany")
    await page.wait_for_selector("#kSteps:not([hidden])")
    # A wait can't be a whole key, only a step
    assert await page.locator("#kDo option[value='wait']").get_attribute("hidden") is None
    await page.click("#kAddWait")
    await page.fill("#kf-seconds", "3")
    await page.locator("#kf-seconds").dispatch_event("change")
    await page.click("#kAddStep")
    await page.select_option("#kDo", "stream.start")
    await page.fill("#kLabel", "Go live")
    assert await page.locator("#kStepList li").count() == 3
    assert "Wait 3 s" in await page.inner_text("#kStepList li >> nth=1")
    # Move the wait to the end and back
    await page.click("#kStepList li >> nth=1 >> button[aria-label^='Move down']")
    assert "Wait 3 s" in await page.inner_text("#kStepList li >> nth=2")
    await page.click("#kStepList li >> nth=2 >> button[aria-label^='Move up']")
    await page.click("#kDone")
    assert "3 steps" in await page.inner_text("#deckKeys .key >> nth=0")
    await page.click("#editToggle")  # Save
    await page.wait_for_selector("#toast:has-text('Saved')")

    key = hub.settings.pages[0].keys[0]
    assert key.label == "Go live" and key.multi
    assert [(step.do, step.fields) for step in key.steps] == [
        ("scene", {"name": "Starting soon"}),
        ("wait", {"seconds": "3"}),
        ("stream.start", {}),
    ]


async def test_a_one_action_key_never_offers_wait(window):
    page, fake, hub, saved = window
    await page.goto(page.url.split("#")[0] + "#deck")
    await page.click("#editToggle")
    await page.wait_for_selector(".key.add")
    await page.click("#deckKeys .key >> nth=0")
    assert await page.locator("#kDo option[value='wait']").get_attribute("hidden") == ""


# Sharing decks


async def test_save_a_deck_to_a_file_and_add_it_back(window, tmp_path):
    import json

    page, fake, hub, saved = window
    await page.goto(page.url.split("#")[0] + "#settings")
    async with page.expect_download() as info:
        await page.click("#deckExport")
    download = await info.value
    assert download.suggested_filename == "Streaming deck.json"
    file = tmp_path / "Streaming deck.json"
    await download.save_as(file)
    data = json.loads(file.read_text())
    assert data["kind"] == "decks" and [d["name"] for d in data["decks"]] == ["Streaming"]

    # Add a sneaky key to the file: the preview must name it before anything is added.
    data["decks"][0]["pages"][0]["keys"].append(
        {"label": "Notes", "action": {"do": "app", "path": "C:/Apps/notes.exe"}}
    )
    file.write_text(json.dumps(data))
    await page.set_input_files("#importFile", str(file))
    await page.wait_for_selector("#importer:not([hidden])")
    assert "Streaming 2" in await page.inner_text("#importList")
    assert "Notes (Streaming 2)" in await page.inner_text("#importRuns")
    assert "Notes (Streaming 2)" in await page.inner_text("#importMissing")
    assert '"Streaming" becomes "Streaming 2"' in await page.inner_text("#importRenamed")
    assert [p.name for p in hub.settings.profiles] == ["Streaming"]  # nothing added yet
    await page.click("#importGo")
    await page.wait_for_selector("#importer", state="hidden")
    await page.wait_for_selector(".deck-chip:has-text('Streaming 2')")
    assert [p.name for p in hub.settings.profiles] == ["Streaming", "Streaming 2"]
    assert hub.settings.profile.name == "Streaming"
    assert hub.laptop.calls == []  # adding runs nothing


async def test_a_file_that_isnt_decks_is_refused_with_a_reason(window, tmp_path):
    page, fake, hub, saved = window
    await page.goto(page.url.split("#")[0] + "#settings")
    file = tmp_path / "photo.json"
    file.write_text('{"hello": "world"}')
    await page.set_input_files("#importFile", str(file))
    await page.wait_for_selector("#importer:not([hidden])")
    assert "no decks in it" in await page.inner_text("#importProblems")
    assert await page.locator("#importGo").is_hidden()
    await page.click("#importCancel")
    await page.wait_for_selector("#importer", state="hidden")


# Folders


async def test_make_a_folder_and_fill_it(window):
    page, fake, hub, saved = window
    await page.goto(page.url.split("#")[0] + "#deck")
    await page.click("#editToggle")
    await page.wait_for_selector(".key.add")
    await page.click(".key.add")
    await page.fill("#kLabel", "Sounds")
    await page.click("#kFolder")
    await page.wait_for_selector("#kFolderBox:not([hidden])")
    assert await page.locator("#kAction").is_hidden()
    await page.click("#kOpenFolder")
    await page.wait_for_selector("#crumbs:not([hidden])")
    assert await page.inner_text("#crumbName") == "Sounds"
    # Inside: add a key, and no folder can go in a folder.
    await page.click(".key.add")
    assert await page.locator("#kFolder").is_hidden()
    await page.select_option("#kDo", "lock")
    await page.fill("#kLabel", "Lock")
    await page.click("#kDone")
    await page.click("#crumbBack")
    await page.wait_for_selector("#crumbs", state="hidden")
    assert "Folder · 1 key" in await page.inner_text("#deckKeys .key.folder")
    await page.click("#editToggle")  # Save
    await page.wait_for_selector("#toast:has-text('Saved')")
    folder = hub.settings.pages[0].keys[-1]
    assert folder.is_folder and folder.label == "Sounds"
    assert [(k.label, k.action.do) for k in folder.folder[0].keys] == [("Lock", "lock")]
    # Out of the editor, a folder opens with a click to show what's inside.
    await page.click("#deckKeys .key.folder")
    await page.wait_for_selector("#deckKeys .key:has-text('Lock')")
    await page.click("#crumbBack")
    await page.wait_for_selector("#deckKeys .key:has-text('Gameplay')")


async def test_pick_a_colour_and_an_icon_for_a_key(window):
    page, fake, hub, saved = window
    await page.goto(page.url.split("#")[0] + "#deck")
    await page.click("#editToggle")
    await page.wait_for_selector(".key.add")
    await page.click("#deckKeys .key >> nth=0")
    await page.click("#kColors [aria-label='purple']")
    await page.click("#kIconBtn")
    await page.click("#kIconGrid [aria-label='music']")
    assert "Chosen: music" in await page.inner_text("#kIconBtn")
    # Changing what the key does keeps the chosen icon.
    await page.select_option("#kDo", "replay.save")
    assert "Chosen: music" in await page.inner_text("#kIconBtn")
    await page.click("#kDone")
    assert await page.get_attribute("#deckKeys .key >> nth=0", "data-color") == "purple"
    await page.click("#editToggle")  # Save
    await page.wait_for_selector("#toast:has-text('Saved')")
    key = hub.settings.pages[0].keys[0]
    assert (key.color, key.icon, key.action.do) == ("purple", "music", "replay.save")


async def test_home_says_what_to_fix_before_going_live(window):
    page, fake, hub, saved = window
    await page.wait_for_selector("#precheckCard:not([hidden])")
    assert "Your mic is on." in await page.inner_text("#precheckOk")  # passed: a small tick
    await fake.set_muted(MIC, True)
    await page.wait_for_selector("#precheckList li.bad:has-text('Your mic is muted.')")
    await page.click("#precheckList button:has-text('Unmute')")
    await until(lambda: not fake.muted[MIC])
    await page.wait_for_selector("#precheckOk li.ok:has-text('Your mic is on.')")
    await fake.set_output("stream", True)
    await page.wait_for_selector("#precheckCard", state="hidden")  # live: nothing to check


async def test_scenes_added_to_obs_later_are_offered_on_the_deck_page(window):
    page, fake, hub, saved = window
    await page.goto(page.url.split("#")[0] + "#deck")
    await fake.add_scene("Outro")
    await page.wait_for_selector("#missingScenes:not([hidden])")
    assert await page.inner_text("#missingTitle") == "1 scene in OBS has no key yet"
    assert await page.inner_text("#missingNames") == "Outro"
    await page.click("#missingAdd")
    await page.wait_for_selector("#deckKeys .key:has-text('Outro')")
    await page.wait_for_selector("#missingScenes", state="hidden")
    assert hub.settings.pages[0].keys[-1].action.fields == {"name": "Outro"}


async def test_a_deck_can_switch_by_itself(window):
    page, fake, hub, saved = window
    await page.goto(page.url.split("#")[0] + "#deck")
    await page.wait_for_selector("#autoWords:has-text('Comes up when you pick it')")
    await page.click("#autoChange")
    await page.wait_for_selector("#autoDialog:not([hidden])")
    assert "obs64.exe" in await page.inner_text("#autoApps")  # its starting deck's program
    await page.fill("#autoProgram", "Zoom")
    await page.click("#autoAddBtn")
    await page.check("#autoLive")
    await page.click("#autoSave")
    await page.wait_for_selector("#autoDialog", state="hidden")
    profile = hub.settings.profile
    assert profile.apps == ("zoom.exe",) and profile.on_live
    await page.wait_for_selector("#autoWords:has-text('when Zoom is in front')")
    assert "while you're live" in await page.inner_text("#autoWords")


async def test_saving_edits_goes_to_the_deck_being_edited(window):
    page, fake, hub, saved = window
    await hub.add_templates(["work"])
    hub.use_profile("Streaming")
    await page.goto(page.url.split("#")[0] + "#deck")
    await page.click("#editToggle")
    await page.wait_for_selector(".key.add")
    await page.click(".key.add")
    await page.fill("#kLabel", "Extra")
    await page.click("#kDone")
    hub.use_profile("Work")  # the phone's deck changes by itself meanwhile
    await page.click("#editToggle")  # Save
    await page.wait_for_selector("#toast:has-text('Saved')")
    streaming, work = hub.settings.profiles
    assert streaming.pages[0].keys[-1].label == "Extra"
    assert all(key.label != "Extra" for page_ in work.pages for key in page_.keys)


async def test_switch_rules_go_to_the_deck_the_dialog_was_for(window):
    page, fake, hub, saved = window
    await hub.add_templates(["meetings"])
    hub.use_profile("Streaming")
    await page.goto(page.url.split("#")[0] + "#deck")
    await page.wait_for_selector(".deck-chip.on:has-text('Streaming')")
    await page.click("#autoChange")
    await page.wait_for_selector("#autoDialog:not([hidden])")
    hub.use_profile("Meetings")  # the phone's deck changes while the dialog is open
    await page.check("#autoLive")
    await page.click("#autoSave")
    await page.wait_for_selector("#autoDialog", state="hidden")
    streaming, meetings = hub.settings.profiles
    assert streaming.on_live and not meetings.on_live


def with_two_controls(hub):
    """The first deck has one non-scene key (Cam); add Record, so favourites have two."""
    from dataclasses import replace

    from project_control.core.settings import Action, Key

    main = hub.settings.pages[0]
    rec = Key("Rec", Action("record.toggle"), "record")
    hub.use_settings(hub.settings.with_pages((replace(main, keys=(*main.keys, rec)),)))
    keys = hub.settings.pages[0].keys
    return keys[-1], keys[-2]  # Rec, Cam


async def test_favourites_are_suggested_and_put_first_on_a_click(window):
    page, fake, hub, saved = window
    rec, cam = with_two_controls(hub)
    for _ in range(3):
        hub.usage.count("Streaming", rec)
    hub.usage.count("Streaming", cam)
    await page.goto(page.url.split("#")[0] + "#deck")
    await page.wait_for_timeout(300)
    assert await page.locator("#suggestCard").is_hidden()  # four presses: far too few
    for _ in range(20):
        hub.usage.count("Streaming", rec)
    for _ in range(12):
        hub.usage.count("Streaming", cam)
    await page.wait_for_selector("#suggestCard:not([hidden])")
    assert await page.inner_text("#suggestNames") == "Rec, Cam"
    await page.click("#suggestApply")
    await page.wait_for_selector("#suggestCard", state="hidden")
    assert [key.label for key in hub.settings.pages[0].keys[:2]] == ["Rec", "Cam"]


async def test_not_now_rests_suggestions_for_two_weeks_and_settings_turns_them_off(window):
    page, fake, hub, saved = window
    rec, cam = with_two_controls(hub)
    for _ in range(20):
        hub.usage.count("Streaming", rec)
    for _ in range(12):
        hub.usage.count("Streaming", cam)
    await page.goto(page.url.split("#")[0] + "#deck")
    await page.wait_for_selector("#suggestCard:not([hidden])")
    await page.click("#suggestSkip")
    await page.wait_for_selector("#suggestCard", state="hidden")
    for _ in range(30):
        hub.usage.count("Streaming", cam)  # the counts change: still resting
    await page.wait_for_timeout(1500)
    assert await page.locator("#suggestCard").is_hidden()
    rest = await page.evaluate("Number(localStorage.getItem('deck.suggestRestUntil'))")
    days = (rest / 1000 - await page.evaluate("Date.now() / 1000")) / 86400
    assert 13.9 < days <= 14
    await page.goto(page.url.split("#")[0] + "#settings")
    await page.uncheck("#suggestOn")
    assert await page.evaluate("localStorage.getItem('deck.suggestOff')") == "1"


async def test_the_sidebar_is_one_list_most_used_first(window):
    page, fake, hub, saved = window
    pages = await page.eval_on_selector_all(".nav a", "els => els.map(e => e.dataset.page)")
    assert pages == [
        "home",
        "deck",
        "sounds",
        "micguard",
        "obs",
        "phones",
        "settings",
        "check",
        "about",
    ]
    assert await page.locator("nav.nav").count() == 1


async def test_drag_a_key_to_a_new_place_while_editing(window):
    page, fake, hub, saved = window
    await page.goto(page.url.split("#")[0] + "#deck")
    await page.click("#editToggle")
    await page.wait_for_selector("#dragHint:not([hidden])")
    labels = [key.label for key in hub.settings.pages[0].keys]
    first = page.locator("#deckKeys .key").nth(0)
    third = page.locator("#deckKeys .key").nth(2)
    box = await third.bounding_box()
    await first.drag_to(third, target_position={"x": box["width"] - 4, "y": box["height"] / 2})
    words = "els => els.map(e => e.textContent)"
    shown = await page.eval_on_selector_all("#deckKeys .key b", words)
    assert shown[:3] == [labels[1], labels[2], labels[0]]
    await page.click("#editToggle")  # Save
    for _ in range(50):
        if [key.label for key in hub.settings.pages[0].keys][:3] == shown[:3]:
            break
        await page.wait_for_timeout(50)
    assert [key.label for key in hub.settings.pages[0].keys][:3] == shown[:3]


async def test_the_first_run_tour_shows_once_and_again_on_request(window):
    page, fake, hub, saved = window
    await page.evaluate("localStorage.removeItem('deck.tourDone')")
    await page.add_init_script("localStorage.removeItem('deck.tourDone')")
    await page.reload()
    await page.wait_for_selector("#tour:not([hidden])")
    assert await page.inner_text("#tourTitle") == "Connect your phone"
    assert "#phones" in page.url
    steps = ["Your decks", "Your safety net", "Mic Guard", "Inside OBS too"]
    for title in steps:
        await page.click("#tourNext")
        await page.wait_for_selector(f"#tourTitle:has-text('{title}')")
    assert await page.inner_text("#tourNext") == "Done"
    await page.click("#tourNext")
    await page.wait_for_selector("#tour", state="hidden")
    assert await page.evaluate("localStorage.getItem('deck.tourDone')") == "1"
    await page.goto(page.url.split("#")[0] + "#settings")
    await page.click("#tourAgain")
    await page.wait_for_selector("#tour:not([hidden])")
    await page.click("#tourSkip")
    await page.wait_for_selector("#tour", state="hidden")


async def test_a_filter_key_picks_from_the_sources_own_filters(window):
    page, fake, hub, saved = window
    await page.goto(page.url.split("#")[0] + "#deck")
    await page.click("#editToggle")
    await page.wait_for_selector(".key.add")
    await page.click(".key.add")
    await page.select_option("#kDo", "filter.toggle")
    await page.select_option("#kf-source", MIC)
    await page.wait_for_selector("#kf-filter option[value='Compressor']", state="attached")
    await page.select_option("#kf-filter", "Compressor")
    await page.fill("#kLabel", "Compressor")
    await page.click("#kDone")
    await page.click("#editToggle")  # Save
    await page.wait_for_selector("#toast:has-text('Saved')")
    key = hub.settings.pages[0].keys[-1]
    assert key.action.do == "filter.toggle"
    assert key.action.fields == {"source": MIC, "filter": "Compressor"}


async def test_pin_a_key_to_the_phones_bottom_bar(window):
    page, fake, hub, saved = window
    assert [key.label for key in hub.settings.profile.bar] == ["Clip"]  # the first deck
    await page.goto(page.url.split("#")[0] + "#deck")
    await page.click("#editToggle")  # the bottom bar is set while editing
    await page.wait_for_selector("#barPreview .bar-slot.pinned:has-text('Clip')")
    await page.click("#barPreview .unpin")  # Clip goes back onto the page
    await page.wait_for_selector("#deckKeys .key:has-text('Clip')")
    cam = page.locator("#deckKeys .key:has-text('Cam')")
    await cam.drag_to(page.locator("#barPreview"))
    await page.wait_for_selector("#barPreview .bar-slot.pinned:has-text('Cam')")
    await page.click("#deckKeys .key:has-text('Clip')")
    await page.click("#kPin")
    await page.wait_for_selector("#barPreview .bar-slot.pinned:has-text('Clip')")
    await page.click("#deckKeys .key:has-text('Gameplay')")
    await page.click("#kPin")  # a third: refused
    await page.wait_for_selector("#toast:has-text('Unpin one first')")
    await page.click("#editToggle")  # Save
    for _ in range(60):
        if [key.label for key in hub.settings.profile.bar] == ["Cam", "Clip"]:
            break
        await page.wait_for_timeout(50)
    assert [key.label for key in hub.settings.profile.bar] == ["Cam", "Clip"]
    labels = [key.label for key in hub.settings.pages[0].keys]
    assert "Cam" not in labels and "Clip" not in labels


async def test_quit_from_the_window_stops_the_app(window):
    page, fake, hub, saved = window
    await page.click("#quitBtn")  # the confirm question is accepted
    await page.wait_for_selector("#stopped:not([hidden])")
    for _ in range(40):
        if getattr(hub, "quit_asked", False):
            break
        await page.wait_for_timeout(50)
    assert hub.quit_asked


OWN_WINDOW = """
window.windowCalls = [];
window.pywebview = {api: {
  set_close: function (choice) { window.windowCalls.push('set:' + choice); },
  close: function (quit) { window.windowCalls.push('close:' + quit); }
}};
"""


async def test_closing_the_own_window_asks_and_can_remember(window):
    page, fake, hub, saved = window
    await page.add_init_script(OWN_WINDOW)
    await page.goto(page.url.split("#")[0] + "#settings")
    await page.reload()  # a hash change alone doesn't load the page again
    await page.wait_for_selector("#closeChoiceCard:not([hidden])")
    assert await page.inner_text("#closeHint") == (
        "Closing this window asks whether to keep running."
    )
    await page.evaluate("window.deckAskClose()")  # what the close button does
    await page.wait_for_selector("#closeAsk:not([hidden])")
    await page.check("#closeRemember")
    await page.click("#closeKeep")
    await page.wait_for_selector("#closeAsk", state="hidden")
    assert await page.evaluate("localStorage.getItem('deck.onClose')") == "keep"
    assert await page.evaluate("window.windowCalls") == ["set:keep", "close:false"]
    assert await page.get_attribute("#closeChoice [data-value='keep']", "aria-checked") == "true"
    assert not getattr(hub, "quit_asked", False)  # the app keeps running


async def test_a_two_way_key_is_made_in_the_editor(window):
    page, fake, hub, saved = window
    await page.goto(page.url.split("#")[0] + "#deck")
    await page.click("#editToggle")
    await page.click("#deckKeys .key:has-text('Cam')")
    await page.check("#kTwo")
    await page.wait_for_selector("#kLabel2Field:not([hidden])")
    await page.fill("#kLabel2", "Cam back")
    await page.dispatch_event("#kLabel2", "input")
    await page.click("#kSide1")
    await page.click("#kDone")
    await page.wait_for_selector("#deckKeys .key:has-text('then Cam back')")
    await page.click("#editToggle")  # Save
    for _ in range(60):
        cam = next(k for k in hub.settings.pages[0].keys if k.label == "Cam")
        if cam.second is not None:
            break
        await page.wait_for_timeout(50)
    assert cam.second is not None and cam.second.label == "Cam back"


async def test_you_and_your_theme_on_the_laptop(window):
    page, fake, hub, saved = window
    await page.goto(page.url.split("#")[0] + "#settings")
    await page.fill("#meName", "Sanket")
    await page.click("#meColors [aria-label='green']")
    await page.click("#meSave")
    for _ in range(60):
        if hub.settings.me_name == "Sanket":
            break
        await page.wait_for_timeout(50)
    assert (hub.settings.me_name, hub.settings.me_color) == ("Sanket", "green")
    await page.wait_for_selector("#meChip:not([hidden])")
    await page.click(".theme-pick:has-text('Light')")
    assert "theme-light" in await page.get_attribute("body", "class")
    await page.goto(page.url.split("#")[0] + "#home")
    await page.wait_for_selector("#greet:has-text('Sanket')")


async def test_sounds_are_added_tried_and_deleted_on_the_laptop(window, tmp_path):
    page, fake, hub, saved = window
    page.on("dialog", lambda dialog: dialog.accept())
    await page.goto(page.url.split("#")[0] + "#sounds")
    await page.wait_for_selector("#soundEmpty:not([hidden])")
    horn = tmp_path / "air_horn.mp3"
    horn.write_bytes(b"ID3 horn")
    await page.set_input_files("#soundFile", str(horn))
    await page.wait_for_selector(".sound-tile:has-text('air horn')")
    assert [s.name for s in hub.sounds.sounds] == ["air horn"]
    await page.click(".sound-tile .sound-play")
    await page.wait_for_selector("#toast:has-text('Playing air horn')")
    await page.click(".sound-tile button[aria-label^='Delete']")
    await page.wait_for_selector("#soundEmpty:not([hidden])")
    assert hub.sounds.sounds == []


async def test_files_dropped_on_the_add_box_of_the_grid(window):
    page, fake, hub, saved = window
    await page.goto(page.url.split("#")[0] + "#sounds")
    await page.wait_for_selector("#soundDrop:has-text('Add sounds')")  # the grid's last box
    drag = await page.evaluate_handle(
        "() => { const d = new DataTransfer();"
        " d.items.add(new File(['ID3 one'], 'drum_roll.mp3', {type: 'audio/mpeg'}));"
        " d.items.add(new File(['ID3 two'], 'laugh.wav', {type: 'audio/wav'}));"
        " return d; }"
    )
    await page.dispatch_event("#soundDrop button", "dragenter", {"dataTransfer": drag})
    await page.dispatch_event("#soundDrop button", "dragover", {"dataTransfer": drag})
    await page.wait_for_selector("#soundDrop.hot .when-files:has-text('Drop to add')")
    await page.dispatch_event("#soundDrop button", "dragleave", {"dataTransfer": drag})
    await page.wait_for_selector("#page-sounds:not(.files-over)")  # left: back to normal
    await page.dispatch_event("#soundDrop button", "dragenter", {"dataTransfer": drag})
    await page.dispatch_event("#soundDrop button", "drop", {"dataTransfer": drag})
    await page.wait_for_selector(".sound-tile:has-text('laugh')")
    assert [s.name for s in hub.sounds.sounds] == ["drum roll", "laugh"]
    # the add box stays last, after the sounds
    assert await page.locator("#soundGrid > li").last.get_attribute("id") == "soundDrop"


async def test_volumes_move_in_steps_of_five_with_a_master(window):
    page, fake, hub, saved = window
    hub.sounds.add("Horn", "horn.mp3", b"ID3 horn")
    await page.goto(page.url.split("#")[0] + "#sounds")
    tile = page.locator(".sound-tile:has-text('Horn')")
    await tile.wait_for()
    assert await tile.locator("output").inner_text() == "100%"
    assert await page.locator(".vol button, .sound-master button").count() == 0  # a slider only
    await tile.locator("input[type='range']").press("ArrowLeft")  # one step: 5
    await tile.locator("output:has-text('95%')").wait_for()
    for _ in range(50):
        if hub.sounds.sounds[0].volume == 95:
            break
        await asyncio.sleep(0.02)
    assert hub.sounds.sounds[0].volume == 95
    await page.press("#soundMaster", "ArrowLeft")
    await page.wait_for_selector("#soundMasterValue:has-text('95%')")
    for _ in range(50):
        if hub.sounds.master == 95:
            break
        await asyncio.sleep(0.02)
    assert hub.sounds.master == 95
    await tile.locator(".sound-play").click()
    await page.wait_for_selector("#toast:has-text('Playing Horn')")
    from project_control.core.sounds import SOURCE_NAME

    mul = 10 ** (fake.volumes[SOURCE_NAME] / 20)
    assert abs(mul - 0.95 * 0.95) < 0.01  # its own volume times the master


async def test_settings_lists_backups_and_restores_one(window, tmp_path):
    from dataclasses import replace

    from project_control.core.backups import Backups
    from project_control.core.settings import save

    page, fake, hub, saved = window
    file = tmp_path / "backup-test.json"
    old = replace(hub.settings, profiles=(replace(hub.settings.profiles[0], name="Old deck"),))
    save(file, old)
    hub.backups = Backups(tmp_path / "backups", file)
    hub.backups.before_save()
    await page.goto(page.url.split("#")[0] + "#settings")
    row = page.locator("#backupList li").first
    await row.wait_for()
    assert "1 deck" in await row.inner_text()
    page.on("dialog", lambda dialog: dialog.accept())
    await row.locator("button:has-text('Restore')").click()
    await page.wait_for_selector("#toast:has-text('Restored')")
    assert hub.settings.profiles[0].name == "Old deck"


async def test_find_a_key_opens_its_page(window):
    page, fake, hub, saved = window
    await page.goto(page.url.split("#")[0] + "#deck")
    pages = hub.settings.profiles[0].pages
    target_page = len(pages) - 1
    target = pages[target_page].keys[-1]
    await page.click("#editToggle")  # Find a key is for editing a deck
    await page.fill("#keyFind", target.label[:4].lower())
    await page.wait_for_selector(f"#keyFound button:has-text('{target.label}')")
    await page.fill("#keyFind", "nothing like this")
    await page.wait_for_selector("#keyFound li:has-text('No key matches')")
    await page.fill("#keyFind", target.label)
    await page.click(f"#keyFound button:has-text('{target.label}')")
    await page.wait_for_selector(f"#deckKeys .key.found:has-text('{target.label}')")
    if len(pages) > 1:
        tab = page.locator("#deckTabs button").nth(target_page)
        assert "on" in (await tab.get_attribute("class") or "")
    assert await page.is_hidden("#keyFound")


async def test_updates_are_off_until_turned_on_then_home_says_so(window):
    page, fake, hub, saved = window

    async def newer(url):
        return {"version": "99.0.0"}

    hub.updates.fetch = newer
    await page.goto(page.url.split("#")[0] + "#settings")
    assert not await page.is_checked("#updatesOn")
    await page.check("#updatesOn")
    await page.wait_for_selector("#toast:has-text('new version')")
    assert hub.settings.check_updates
    await page.goto(page.url.split("#")[0] + "#home")
    await page.wait_for_selector("#updateNote:has-text('Version 99.0.0 is out')")
    await page.click("#updateGet")
    await page.wait_for_selector("#toast:has-text('Opening the website')")
    assert ("open_website", "https://krez-control.netlify.app") in hub.laptop.calls
    hub.updates.turn(False)


async def test_clicking_a_key_runs_it_and_editing_opens_it(window):
    page, fake, hub, saved = window
    await page.goto(page.url.split("#")[0] + "#deck")
    other = next(s for s in fake.scenes if s != fake.current_scene)
    await page.click(f"#deckKeys .key:has-text('{other}')")
    for _ in range(60):
        if fake.current_scene == other:
            break
        await page.wait_for_timeout(50)
    assert fake.current_scene == other  # a click outside editing presses the key
    assert await page.is_hidden("#drawer")
    await page.click("#editToggle")
    await page.click(f"#deckKeys .key:has-text('{other}')")
    await page.wait_for_selector("#drawer:not([hidden])")  # while editing, it opens


async def test_tabs_move_and_hide_sounds_and_chat_while_editing(window):
    page, fake, hub, saved = window
    await page.goto(page.url.split("#")[0] + "#deck")
    await page.wait_for_selector("#deckTabs .extra-tab:has-text('Chat')")
    assert await page.locator("#deckTabs .tab-tools").count() == 0  # tools only when editing
    await page.click("#editToggle")
    chat = page.locator("#deckTabs .tab-wrap:has(.extra-tab:has-text('Chat'))")
    await chat.locator("button[aria-label^='Hide']").click()
    sounds = page.locator("#deckTabs .tab-wrap:has(.extra-tab:has-text('Sounds'))")
    await sounds.locator("button[aria-label='Move left']").click()
    await page.click("#editToggle")  # Save deck
    for _ in range(60):
        if hub.settings.profile.hide_tabs == ("chat",):
            break
        await page.wait_for_timeout(50)
    assert hub.settings.profile.hide_tabs == ("chat",)
    order = hub.settings.profile.tab_order
    assert order.index("sounds") < len(order) - 2  # moved before the last page



async def test_select_keys_to_colour_move_and_delete_them_together(window):
    page, fake, hub, saved = window
    await page.goto(page.url.split("#")[0] + "#deck")
    await page.click("#editToggle")
    await page.click("#pickToggle")
    keys = page.locator("#deckKeys .key[role='checkbox']")
    first, second = await keys.nth(0).inner_text(), await keys.nth(1).inner_text()
    await keys.nth(0).click()
    await keys.nth(1).click()
    await page.wait_for_selector("#bulkCount:has-text('2 keys selected')")
    await page.select_option("#bulkColor", "orange")
    await page.click("#bulkDelete")  # answered "yes" by the test's dialog helper
    await page.wait_for_selector("#bulkCount:has-text('0 keys selected')")
    await page.click("#bulkDone")
    await page.click("#editToggle")  # Save deck
    labels = [key.label for key in hub.settings.pages[0].keys]
    for _ in range(60):
        labels = [key.label for key in hub.settings.pages[0].keys]
        if first.split("\n")[0] not in labels:
            break
        await page.wait_for_timeout(50)
    assert first.split("\n")[0] not in labels and second.split("\n")[0] not in labels
