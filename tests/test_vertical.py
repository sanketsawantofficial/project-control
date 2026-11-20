"""Vertical streams through the Aitum Vertical plugin, against the stand-in OBS that
answers as the plugin's source does (vendor "aitum-vertical-canvas")."""

import asyncio

import pytest

from project_control.core.actions import FakeLaptop
from project_control.core.deckgen import build_deck, deck_from_obs
from project_control.core.hub import Hub
from project_control.core.settings import Action
from project_control.core.vertical import Vertical
from project_control.obs import ObsClient
from project_control.obs.fake import FakeObs

MIC = "Mic/Aux"
UPRIGHT = ("Vertical main", "Vertical chat")


async def until(check, seconds=2.0):
    loop = asyncio.get_running_loop()
    deadline = loop.time() + seconds
    while not check():
        assert loop.time() < deadline, "timed out"
        await asyncio.sleep(0.02)


@pytest.fixture
async def rig():
    from project_control.app import EVENTS

    async with FakeObs(vertical=UPRIGHT) as fake:
        settings = build_deck(fake.scenes, mic=MIC, camera="Webcam", replay=True)
        hub = Hub(settings, FakeLaptop())
        async with ObsClient(fake.host, fake.port, events=EVENTS) as client:
            await hub.attach(client)
            yield fake, hub


async def test_no_plugin_no_vertical():
    async with FakeObs() as fake, ObsClient(fake.host, fake.port) as client:
        assert await Vertical.find(client, lambda: None) is None
        hub = Hub(build_deck(fake.scenes, mic=MIC, camera="", replay=False), FakeLaptop())
        await hub.attach(client)
        assert hub.state_message()["vertical"] is None
        outcome = await hub.runner.run(Action("vertical.scene", {"name": "x"}))
        assert not outcome.ok and "Aitum Vertical plugin" in outcome.text


async def test_the_vertical_canvas_is_found_with_its_scenes_and_state(rig):
    fake, hub = rig
    vertical = hub.live.vertical
    assert vertical.scenes == list(UPRIGHT) and vertical.scene == "Vertical main"
    assert hub.state_message()["vertical"] == {
        "scene": "Vertical main",
        "live": False,
        "liveSince": None,
        "recording": False,
        "backtrack": True,
    }


async def test_switching_a_vertical_scene_is_confirmed_by_the_plugin(rig):
    fake, hub = rig
    outcome = await hub.runner.run(Action("vertical.scene", {"name": "Vertical chat"}))
    assert outcome.ok and outcome.text == "Vertical: Vertical chat"
    assert fake.vertical_scene == "Vertical chat"
    await until(lambda: hub.state_message()["vertical"]["scene"] == "Vertical chat")
    wrong = await hub.runner.run(Action("vertical.scene", {"name": "Not there"}))
    assert not wrong.ok and wrong.text == "Not there isn't a vertical scene"


async def test_going_live_vertical_shows_only_when_the_plugin_says_so(rig):
    fake, hub = rig
    outcome = await hub.runner.run(Action("vertical.stream.start"))
    assert outcome.ok and outcome.text == "Vertical stream starting"
    await until(lambda: hub.state_message()["vertical"]["live"])
    assert hub.state_message()["live"] is False  # the main stream is its own
    again = await hub.runner.run(Action("vertical.stream.start"))
    assert not again.ok and again.text == "Your vertical stream is already live"
    stop = await hub.runner.run(Action("vertical.stream.stop"))
    assert stop.ok
    await until(lambda: not hub.state_message()["vertical"]["live"])
    not_live = await hub.runner.run(Action("vertical.stream.stop"))
    assert not not_live.ok and not_live.text == "Your vertical stream isn't live"


async def test_vertical_recording_and_clips(rig):
    fake, hub = rig
    assert (await hub.runner.run(Action("vertical.record.toggle"))).ok
    await until(lambda: hub.state_message()["vertical"]["recording"])
    clip = await hub.runner.run(Action("vertical.clip"))
    assert clip.ok and clip.text == "Vertical clip saved" and fake.vertical_clips == 1
    hub.live.vertical.backtrack = False
    off = await hub.runner.run(Action("vertical.clip"))
    assert not off.ok and "Backtrack" in off.text


async def test_the_check_before_going_live_covers_the_vertical_stream(rig):
    fake, hub = rig
    await fake.set_muted(MIC, True)
    await until(lambda: hub.live.mic_muted)
    held = await hub.runner.run(Action("vertical.stream.start"))
    assert not held.ok and held.check and not fake.vertical_streaming
    assert (await hub.runner.run(Action("vertical.stream.start"), checked=True)).ok
    await until(lambda: hub.live.vertical.streaming)
    assert [c.id for c in hub.before_live(vertical=True)] == ["live"]  # live: nothing held


async def test_vertical_scenes_without_keys_are_offered(rig):
    fake, hub = rig
    assert hub.missing_scenes(vertical=True) == list(UPRIGHT)
    outcome = hub.add_scenes([], list(UPRIGHT))
    assert outcome.ok and outcome.text == "Added 2 scene keys"
    page = hub.settings.pages[-1]
    assert page.name == "Vertical" and [k.label for k in page.keys] == list(UPRIGHT)
    assert hub.missing_scenes(vertical=True) == []
    keys = hub.deck_message()["pages"][-1]["keys"]
    assert keys[0]["vscene"] == "Vertical main" and keys[0]["icon"] == "vertical"


async def test_a_first_deck_gets_a_vertical_page(rig):
    fake, hub = rig
    built = await deck_from_obs(hub.live.obs)
    page = built.pages[-1]
    assert page.name == "Vertical"
    assert [k.action.do for k in page.keys] == [
        "vertical.scene",
        "vertical.scene",
        "vertical.clip",
        "vertical.stream.start",
    ]
