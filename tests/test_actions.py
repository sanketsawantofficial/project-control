"""Keys, Panic and Undo, run against the stand-in OBS and a pretend laptop."""

import pytest

from project_control.core.actions import ActionRunner, FakeLaptop, Outcome
from project_control.core.settings import Action
from project_control.obs import ObsClient
from project_control.obs.fake import FakeObs, _id

MIC = "Mic/Aux"


@pytest.fixture
async def fake():
    async with FakeObs() as server:
        yield server


@pytest.fixture
def laptop() -> FakeLaptop:
    return FakeLaptop()


@pytest.fixture
async def runner(fake: FakeObs, laptop: FakeLaptop):
    async with ObsClient(fake.host, fake.port) as obs:
        yield ActionRunner(obs, laptop)


def act(do: str, **fields: str) -> Action:
    return Action(do, fields)


# Scenes


async def test_switches_scene(runner: ActionRunner, fake: FakeObs):
    assert await runner.run(act("scene", name="Gameplay")) == Outcome(True, "Switched to Gameplay")
    assert fake.current_scene == "Gameplay"
    assert fake.scene_changes == [("Gameplay", "Fade")]


async def test_a_scene_key_follows_a_rename_by_obs_id(runner: ActionRunner, fake: FakeObs):
    outcome = await runner.run(act("scene", name="Old name", uuid=_id("BRB")))
    assert outcome.ok and fake.current_scene == "BRB"


async def test_a_missing_scene_says_so(runner: ActionRunner, fake: FakeObs):
    outcome = await runner.run(act("scene", name="Outro"))
    assert outcome == Outcome(False, "Outro not found in OBS")
    assert fake.current_scene == "Starting soon"


async def test_a_cut_switches_with_cut_and_puts_the_fade_back(runner: ActionRunner, fake: FakeObs):
    outcome = await runner.run(act("scene", name="BRB", transition="cut"))
    assert outcome.ok
    assert fake.scene_changes == [("BRB", "Cut")]
    assert fake.transition == "Fade"


async def test_the_cut_is_found_by_kind_not_by_its_english_name(fake: FakeObs, laptop):
    fake.transitions = {"Fundido": "fade_transition", "Corte": "cut_transition"}
    fake.transition = "Fundido"
    async with ObsClient(fake.host, fake.port) as obs:
        await ActionRunner(obs, laptop).run(act("scene", name="BRB", transition="cut"))
    assert fake.scene_changes == [("BRB", "Corte")]
    assert fake.transition == "Fundido"


# Sound inputs


async def test_mutes_and_unmutes(runner: ActionRunner, fake: FakeObs):
    assert await runner.run(act("mute", source=MIC)) == Outcome(True, "Mic muted")
    assert fake.muted[MIC]
    assert await runner.run(act("unmute", source=MIC)) == Outcome(True, "Mic on")
    assert not fake.muted[MIC]


async def test_toggle_reports_what_obs_says(runner: ActionRunner, fake: FakeObs):
    assert (
        await runner.run(act("mute.toggle", source="Desktop Audio"))
    ).text == "Desktop Audio muted"
    assert fake.muted["Desktop Audio"]
    assert (await runner.run(act("mute.toggle", source="Desktop Audio"))).text == "Desktop Audio on"


async def test_a_missing_source_says_so(runner: ActionRunner):
    assert await runner.run(act("mute", source="Guest mic")) == Outcome(
        False, "Guest mic not found in OBS"
    )


# Showing and hiding


async def test_hides_and_shows_in_the_live_scene(runner: ActionRunner, fake: FakeObs):
    assert await runner.run(act("hide", source="Webcam")) == Outcome(True, "Webcam hidden")
    assert not fake.visible("Starting soon", "Webcam")
    assert fake.visible("Gameplay", "Webcam")
    assert (await runner.run(act("show.toggle", source="Webcam"))).text == "Webcam showing"
    assert fake.visible("Starting soon", "Webcam")


async def test_hides_in_a_named_scene(runner: ActionRunner, fake: FakeObs):
    assert (await runner.run(act("hide", source="Webcam", scene="Gameplay"))).ok
    assert not fake.visible("Gameplay", "Webcam")
    assert fake.visible("Starting soon", "Webcam")


async def test_hiding_something_not_in_the_scene_says_where(runner: ActionRunner):
    outcome = await runner.run(act("hide", source="Alerts"))
    assert outcome == Outcome(False, "Alerts not found in Starting soon")


# Stream, recording, replay


async def test_stream_start_and_stop(runner: ActionRunner, fake: FakeObs):
    assert await runner.run(act("stream.start")) == Outcome(True, "Stream starting")
    assert fake.streaming
    assert await runner.run(act("stream.start")) == Outcome(False, "You're already live")
    assert await runner.run(act("stream.stop")) == Outcome(True, "Stream ending")
    assert await runner.run(act("stream.stop")) == Outcome(False, "You're not live")


async def test_recording(runner: ActionRunner, fake: FakeObs):
    assert (await runner.run(act("record.toggle"))).text == "Recording"
    assert fake.recording
    assert (await runner.run(act("record.start"))).text == "Already recording"
    assert (await runner.run(act("record.toggle"))).text == "Recording stopped"
    assert (await runner.run(act("record.stop"))).text == "Not recording"


async def test_saves_a_clip(runner: ActionRunner, fake: FakeObs):
    assert await runner.run(act("replay.save")) == Outcome(True, "Clip saved")
    assert fake.replays_saved == 1


async def test_a_clip_with_the_replay_buffer_off_says_how_to_fix_it(
    runner: ActionRunner, fake: FakeObs
):
    fake.replay_buffer = False
    outcome = await runner.run(act("replay.save"))
    assert not outcome.ok and "Replay buffer is off" in outcome.text


# Laptop steps


@pytest.mark.parametrize(
    ("action", "call", "text"),
    [
        (
            act("sound", file="C:\\Sounds\\horn.wav"),
            ("play_sound", "C:\\Sounds\\horn.wav"),
            "Playing horn.wav",
        ),
        (act("media", key="next"), ("media", "next"), "Next track"),
        (act("hotkey", keys="ctrl+shift+m"), ("hotkey", "ctrl+shift+m"), "Pressed ctrl+shift+m"),
        (
            act("app", path="C:\\Apps\\Spotify.exe"),
            ("open_app", "C:\\Apps\\Spotify.exe"),
            "Opened Spotify.exe",
        ),
        (
            act("website", url="https://example.com"),
            ("open_website", "https://example.com"),
            "Website opened",
        ),
    ],
)
async def test_laptop_steps(runner: ActionRunner, laptop: FakeLaptop, action, call, text):
    assert await runner.run(action) == Outcome(True, text)
    assert laptop.calls == [call]


async def test_a_failed_laptop_step_gives_its_reason(runner: ActionRunner, laptop: FakeLaptop):
    laptop.fail["play_sound"] = "horn.wav isn't there any more"
    assert await runner.run(act("sound", file="horn.wav")) == Outcome(
        False, "horn.wav isn't there any more"
    )


# When OBS is gone or slow


async def test_obs_closed_is_said_plainly(fake: FakeObs, laptop: FakeLaptop):
    async with ObsClient(fake.host, fake.port) as obs:
        runner = ActionRunner(obs, laptop)
        await fake.drop_clients()
        await obs.wait_closed()
        assert await runner.run(act("scene", name="BRB")) == Outcome(False, "OBS is closed")
        assert (await runner.panic([act("mute", source=MIC)])).text.startswith("OBS is closed")


async def test_a_slow_obs_is_never_reported_as_done(fake: FakeObs, laptop: FakeLaptop):
    fake.delay = 0.3
    async with ObsClient(fake.host, fake.port) as obs:
        runner = ActionRunner(obs, laptop, timeout=0.1)
        assert await runner.run(act("scene", name="BRB")) == Outcome(
            False, "OBS didn't answer in time"
        )


# Panic and Undo

PANIC = [
    act("mute", source=MIC),
    act("hide", source="Webcam"),
    act("scene", name="BRB", transition="cut"),
]


async def test_panic_hides_everything_with_a_cut(runner: ActionRunner, fake: FakeObs):
    await fake.set_scene("Gameplay")
    outcome = await runner.panic(PANIC)
    assert outcome == Outcome(True, "Hidden. Tap Undo to bring it back.")
    assert fake.muted[MIC]
    assert not fake.visible("Gameplay", "Webcam")
    assert fake.current_scene == "BRB"
    assert fake.scene_changes[-1] == ("BRB", "Cut")
    assert fake.transition == "Fade"
    assert runner.can_undo


async def test_panic_sends_its_steps_in_one_batch(runner: ActionRunner, fake: FakeObs):
    fake.requests.clear()
    await runner.panic(PANIC)
    sent = [name for name, _ in fake.requests]
    start = sent.index("SetCurrentSceneTransition")
    assert sent[start : start + 4] == [
        "SetCurrentSceneTransition",
        "SetInputMute",
        "SetSceneItemEnabled",
        "SetCurrentProgramScene",
    ]


async def test_undo_puts_back_exactly_what_was_on(runner: ActionRunner, fake: FakeObs):
    await fake.set_scene("Gameplay")
    await fake.set_muted("Desktop Audio", True)
    steps = [*PANIC, act("unmute", source="Desktop Audio")]
    await runner.panic(steps)
    assert not fake.muted["Desktop Audio"]
    assert await runner.undo() == Outcome(True, "Back as it was")
    assert fake.current_scene == "Gameplay"
    assert not fake.muted[MIC]
    assert fake.muted["Desktop Audio"]
    assert fake.visible("Gameplay", "Webcam")
    assert not runner.can_undo
    assert await runner.undo() == Outcome(False, "Nothing to undo")


async def test_undo_leaves_hidden_what_was_already_hidden(runner: ActionRunner, fake: FakeObs):
    await fake.set_item_enabled("Starting soon", "Webcam", False)
    await fake.set_muted(MIC, True)
    await runner.panic(PANIC)
    await runner.undo()
    assert not fake.visible("Starting soon", "Webcam")
    assert fake.muted[MIC]


async def test_panic_keeps_going_when_one_step_is_missing(runner: ActionRunner, fake: FakeObs):
    steps = [act("hide", source="Alerts"), act("mute", source="Guest mic"), *PANIC]
    outcome = await runner.panic(steps)
    assert not outcome.ok
    assert "Alerts not found in Starting soon" in outcome.text
    assert "Guest mic not found in OBS" in outcome.text
    assert fake.muted[MIC] and fake.current_scene == "BRB"
    await runner.undo()
    assert not fake.muted[MIC] and fake.current_scene == "Starting soon"


async def test_panic_without_steps_says_where_to_add_them(runner: ActionRunner):
    assert await runner.panic([]) == Outcome(False, "Panic has no steps yet. Add them in Setup.")


async def test_panic_ignores_steps_it_doesnt_allow(runner: ActionRunner, fake: FakeObs):
    outcome = await runner.panic([act("stream.stop"), act("mute", source=MIC)])
    assert outcome.ok and fake.muted[MIC]
    assert not any(name == "StopStream" for name, _ in fake.requests)


async def test_panic_with_no_scene_step_leaves_the_transition_alone(
    runner: ActionRunner, fake: FakeObs
):
    fake.requests.clear()
    await runner.panic([act("mute", source=MIC)])
    assert "SetCurrentSceneTransition" not in [name for name, _ in fake.requests]
