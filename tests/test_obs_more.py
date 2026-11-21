"""More OBS controls: volume, filters, Studio Mode, the virtual camera, pausing, chapters.
Each says what OBS confirmed, against the stand-in that answers as OBS does."""

import pytest

from project_control.core.actions import ActionRunner, FakeLaptop
from project_control.core.deckgen import build_deck
from project_control.core.hub import Hub
from project_control.core.settings import Action
from project_control.obs import ObsClient
from project_control.obs.fake import FakeObs

MIC = "Mic/Aux"


@pytest.fixture
async def obs():
    async with FakeObs() as fake:
        async with ObsClient(fake.host, fake.port) as client:
            yield fake, ActionRunner(client, FakeLaptop())


async def run(runner, do, **fields):
    return await runner.run(Action(do, fields))


async def test_volume_goes_up_and_down_in_steps_never_above_zero(obs):
    fake, runner = obs
    down = await run(runner, "volume.down", source=MIC)
    assert down.ok and down.text == "Mic/Aux: -3 dB" and fake.volumes[MIC] == -3.0
    await run(runner, "volume.up", source=MIC)
    up = await run(runner, "volume.up", source=MIC)
    assert up.text == "Mic/Aux: 0 dB" and fake.volumes[MIC] == 0.0  # never louder
    missing = await run(runner, "volume.up", source="Nothing")
    assert not missing.ok and "not found" in missing.text


async def test_a_filter_turns_on_and_off(obs):
    fake, runner = obs
    off = await run(runner, "filter.toggle", source=MIC, filter="Noise Suppression")
    assert off.ok and off.text == "Noise Suppression off"
    assert fake.filters[MIC]["Noise Suppression"] is False
    on = await run(runner, "filter.toggle", source=MIC, filter="Noise Suppression")
    assert on.text == "Noise Suppression on"
    gone = await run(runner, "filter.toggle", source=MIC, filter="Echo")
    assert not gone.ok and gone.text == "Echo not found on Mic/Aux"


async def test_studio_mode_and_its_transition(obs):
    fake, runner = obs
    off = await run(runner, "studio.transition")
    assert not off.ok and off.text == "Studio Mode is off"
    assert (await run(runner, "studio.toggle")).text == "Studio Mode on"
    before = fake.current_scene
    fake.preview_scene = "BRB"
    assert (await run(runner, "studio.transition")).ok
    assert fake.current_scene == "BRB" and fake.preview_scene == before


async def test_the_virtual_camera_says_what_obs_did(obs):
    fake, runner = obs
    assert (await run(runner, "virtualcam.toggle")).text == "Virtual camera on"
    assert (await run(runner, "virtualcam.toggle")).text == "Virtual camera off"


async def test_pausing_and_marking_need_a_recording(obs):
    fake, runner = obs
    assert (await run(runner, "record.pause.toggle")).text == "You're not recording"
    assert (await run(runner, "chapter.add")).text == "You're not recording"
    await fake.set_output("record", True)
    assert (await run(runner, "record.pause.toggle")).text == "Recording paused"
    assert (await run(runner, "record.pause.toggle")).text == "Recording again"
    marked = await run(runner, "chapter.add")
    assert marked.ok and marked.text == "Moment marked" and len(fake.chapters) == 1
    fake.hybrid_mp4 = False
    no = await run(runner, "chapter.add")
    assert not no.ok and "Hybrid MP4" in no.text


async def test_the_editor_gets_a_sources_filters():
    from project_control.app import EVENTS

    async with FakeObs() as fake:
        hub = Hub(build_deck(fake.scenes, mic=MIC, camera="", replay=False), FakeLaptop())
        async with ObsClient(fake.host, fake.port, events=EVENTS) as client:
            await hub.attach(client)
            assert await hub.obs_filters(MIC) == ["Noise Suppression", "Compressor"]
            assert await hub.obs_filters("Nothing") == []
