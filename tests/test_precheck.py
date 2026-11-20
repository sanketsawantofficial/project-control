"""The check before going live: what would embarrass you on stream, said before it does."""

from dataclasses import replace

import pytest

from project_control.core.actions import ActionRunner, FakeLaptop
from project_control.core.deckgen import build_deck
from project_control.core.hub import Hub
from project_control.core.settings import Action, Key
from project_control.obs import ObsClient
from project_control.obs.fake import FakeObs

MIC = "Mic/Aux"


@pytest.fixture
async def rig():
    from project_control.app import EVENTS

    async with FakeObs() as fake:
        settings = build_deck(fake.scenes, mic=MIC, camera="Webcam", replay=True)
        go = Key("Go live", Action("stream.start"))
        main = settings.pages[0]
        settings = settings.with_pages((replace(main, keys=(*main.keys, go)),))
        hub = Hub(settings, FakeLaptop())
        async with ObsClient(fake.host, fake.port, events=EVENTS) as client:
            await hub.attach(client)
            yield fake, hub


def ids(checks):
    return [check.id for check in checks if not check.ok]


async def test_all_good_means_nothing_held_back(rig):
    fake, hub = rig
    assert ids(hub.before_live()) == []
    words = [check.words for check in hub.before_live()]
    assert "Your mic is on." in words and "Mic Guard is on." in words


async def until(check, seconds=2.0):
    import asyncio

    loop = asyncio.get_running_loop()
    deadline = loop.time() + seconds
    while not check():
        assert loop.time() < deadline, "timed out"
        await asyncio.sleep(0.02)


async def test_each_problem_is_named_with_its_fix(rig):
    fake, hub = rig
    await fake.set_muted(MIC, True)
    await fake.set_replay_buffer(False)
    await fake.set_scene("BRB")  # Panic's break scene
    hub.change_settings(replace(hub.settings, mic_guard=replace(hub.settings.mic_guard, on=False)))
    hub.practice = True
    await until(lambda: hub.live.mic_muted and hub.live.replay is False)
    found = {check.id: check for check in hub.before_live() if not check.ok}
    assert set(found) == {"practice", "mic", "scene", "replay", "micguard"}
    assert (found["mic"].fix, found["mic"].fix_words) == ("unmute", "Unmute")
    assert found["replay"].fix == "replay" and found["micguard"].fix == "micguard"
    assert found["scene"].words == "Your break scene, BRB, is on air." and not found["scene"].fix


async def test_a_replay_buffer_not_set_up_has_no_fix(rig):
    fake, hub = rig
    hub.live.replay = None
    replay = next(check for check in hub.before_live() if check.id == "replay")
    assert not replay.ok and "isn't set up" in replay.words and not replay.fix


async def test_a_silent_mic_is_mentioned(rig):
    fake, hub = rig
    hub.live._last_sound -= 31
    assert "sound" in ids(hub.before_live())


async def test_starting_the_stream_waits_for_the_check(rig):
    fake, hub = rig
    await fake.set_muted(MIC, True)
    await until(lambda: hub.live.mic_muted)
    key = f"0.{len(hub.settings.pages[0].keys) - 1}"
    outcome = await hub.press(hub.deck_id, key)
    assert not outcome.ok and outcome.text == "Not live yet: Your mic is muted."
    assert [check["id"] for check in outcome.check] == ["mic"]
    assert not fake.streaming

    fixed = await hub.fix("unmute")
    assert fixed.ok and fixed.check == () and not fake.muted[MIC]
    started = await hub.go_live()
    assert started.ok and fake.streaming


async def test_going_live_anyway_skips_the_check(rig):
    fake, hub = rig
    await fake.set_muted(MIC, True)
    await until(lambda: hub.live.mic_muted)
    assert (await hub.go_live()).ok and fake.streaming


async def test_one_tap_fixes(rig):
    fake, hub = rig
    await fake.set_replay_buffer(False)
    hub.change_settings(replace(hub.settings, mic_guard=replace(hub.settings.mic_guard, on=False)))
    await until(lambda: hub.live.replay is False)
    replay = await hub.fix("replay")
    assert replay.ok and fake.replay_buffer
    guard = await hub.fix("micguard")
    assert guard.ok and hub.settings.mic_guard.on and guard.check == ()
    assert not (await hub.fix("everything")).ok


async def test_a_key_with_steps_that_unmutes_first_passes_the_check(rig):
    fake, hub = rig
    await fake.set_muted(MIC, True)
    await until(lambda: hub.live.mic_muted)
    steps = (Action("unmute", {"source": MIC}), Action("stream.start"))
    outcome = await hub.runner.run_steps("Go live", steps)
    assert outcome.ok and fake.streaming


async def test_a_key_with_steps_is_held_at_the_stream_step_with_the_check(rig):
    fake, hub = rig
    await fake.set_muted(MIC, True)
    await until(lambda: hub.live.mic_muted)
    steps = (Action("scene", {"name": "Starting soon"}), Action("stream.start"))
    outcome = await hub.runner.run_steps("Go live", steps)
    assert not outcome.ok and outcome.text.startswith("Step 2 of 2: Not live yet")
    assert outcome.check and fake.current_scene == "Starting soon"


async def test_when_already_live_nothing_is_held_back(rig):
    fake, hub = rig
    await fake.set_output("stream", True)
    await fake.set_muted(MIC, True)
    await until(lambda: hub.live.stream == "live" and hub.live.mic_muted)
    assert ids(hub.before_live()) == []
    outcome = await hub.runner.run(Action("stream.start"))
    assert not outcome.ok and outcome.text == "You're already live"


async def test_the_phone_hears_the_check_in_the_ack(rig):
    fake, hub = rig
    await fake.set_muted(MIC, True)
    await until(lambda: hub.live.mic_muted)
    key = f"0.{len(hub.settings.pages[0].keys) - 1}"
    ack = await hub.handle({"type": "press", "n": 3, "deck": hub.deck_id, "key": key})
    assert ack["check"][0]["fix"] == "unmute" and not ack["ok"]
    fixed = await hub.handle({"type": "fix", "n": 4, "what": "unmute"})
    assert fixed["ok"] and fixed["check"] == []
    live = await hub.handle({"type": "golive", "n": 5})
    assert live["ok"] and "check" not in live and fake.streaming


def test_without_obs_there_is_one_problem():
    hub = Hub(build_deck(["A"], mic=MIC, camera="", replay=False), FakeLaptop())
    assert ids(hub.before_live()) == ["obs"]
    assert ActionRunner(None, FakeLaptop()).before_live is None
