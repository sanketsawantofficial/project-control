"""Live state and Mic Guard, fed by the stand-in OBS."""

import pytest

from project_control.core.live import TALKING_WHILE_MUTED, Live
from project_control.core.settings import MicGuardSettings
from project_control.obs import Events, ObsClient
from project_control.obs.fake import FakeObs

MIC = "Mic/Aux"
EVENTS = Events.GENERAL | Events.SCENES | Events.INPUTS | Events.OUTPUTS
LOUD = 0.3  # about -10 dB
QUIET = 0.001  # -60 dB: a quiet room


class Clock:
    def __init__(self) -> None:
        self.now = 1000.0

    def __call__(self) -> float:
        return self.now


class Watch:
    """A Live with everything it sends written down."""

    def __init__(self, obs: ObsClient, settings: MicGuardSettings, clock: Clock):
        self.states: list[dict] = []
        self.alerts: list[dict] = []
        self.live = Live(
            obs,
            settings,
            on_state=self.states.append,
            on_alert=self.alerts.append,
            clock=clock,
            wall=lambda: 1_800_000_000.0,
        )

    @property
    def last(self) -> dict:
        return self.states[-1]


@pytest.fixture
def clock() -> Clock:
    return Clock()


@pytest.fixture
async def fake():
    async with FakeObs() as server:
        yield server


@pytest.fixture
async def obs(fake: FakeObs):
    async with ObsClient(
        fake.host, fake.port, events=EVENTS | Events.INPUT_VOLUME_METERS
    ) as client:
        yield client


async def settle(obs: ObsClient) -> None:
    """Events arrive before the answer to a later request, so this waits for them."""
    await obs.call("GetVersion")


async def watch(obs: ObsClient, clock: Clock, **settings) -> Watch:
    watcher = Watch(obs, MicGuardSettings(**settings), clock)
    await watcher.live.start()
    return watcher


async def feed(fake: FakeObs, obs: ObsClient, clock: Clock, seconds: float, level: float):
    fake.levels[MIC] = level
    for _ in range(int(seconds / 0.05)):
        clock.now += 0.05
        await fake.send_meters()
        await settle(obs)  # so each reading is read at its own moment


# State


async def test_the_first_state_is_what_obs_says(fake: FakeObs, obs: ObsClient, clock: Clock):
    w = await watch(obs, clock)
    assert w.last == {
        "v": 1,
        "type": "state",
        "obs": "connected",
        "scene": "Starting soon",
        "live": False,
        "stream": "off",
        "liveSince": None,
        "recording": False,
        "replay": True,
        "mic": "on",
        "micName": MIC,
        "levels": [  # the phone's Levels: 100 is 0 dB, the top of OBS's fader
            {"which": "mic", "name": MIC, "muted": False, "volume": 100},
            {"which": "desktop", "name": "Desktop Audio", "muted": False, "volume": 100},
        ],
        "vertical": None,  # no vertical canvas plugin in this OBS
    }


async def test_state_follows_obs_and_is_sent_only_on_change(
    fake: FakeObs, obs: ObsClient, clock: Clock
):
    w = await watch(obs, clock)
    await fake.set_scene("Gameplay")
    await fake.set_muted(MIC, True)
    await fake.set_muted("Desktop Audio", True)  # the phone's Levels show it
    await fake.set_muted("Webcam", True)  # not on the phone: no new state
    await fake.set_output("stream", True)
    await fake.set_output("record", True)
    await fake.set_replay_buffer(False)
    await settle(obs)
    assert len(w.states) == 7
    assert w.last["scene"] == "Gameplay"
    assert w.last["mic"] == "muted"
    assert w.last["live"] and w.last["liveSince"] == 1_800_000_000
    assert w.last["recording"] and w.last["replay"] is False
    await fake.set_output("stream", False)
    await settle(obs)
    assert not w.last["live"] and w.last["liveSince"] is None


async def test_joining_mid_stream_works_out_when_it_started(fake: FakeObs, obs: ObsClient, clock):
    await fake.set_output("stream", True)
    fake.stream_started -= 90  # live for 90 seconds already
    w = await watch(obs, clock)
    assert w.last["live"]
    assert 1_800_000_000 - 91 <= w.last["liveSince"] <= 1_800_000_000 - 89


async def test_renames_are_followed(fake: FakeObs, obs: ObsClient, clock: Clock):
    w = await watch(obs, clock)
    await fake.rename_input(MIC, "Blue Yeti")
    await fake.emit(
        "SceneNameChanged",
        {"oldSceneName": "Starting soon", "sceneName": "Soon"},
        Events.SCENES,
    )
    await settle(obs)
    assert w.last["micName"] == "Blue Yeti"
    assert w.last["scene"] == "Soon"


async def test_a_named_mic_wins_over_obs_default(fake: FakeObs, obs: ObsClient, clock: Clock):
    w = await watch(obs, clock, source="Desktop Audio")
    assert w.last["micName"] == "Desktop Audio"


async def test_a_mic_missing_from_obs_shows_as_none(fake: FakeObs, obs: ObsClient, clock: Clock):
    w = await watch(obs, clock, source="Gone")
    assert w.last["mic"] == "none"


async def test_no_replay_buffer_set_up_shows_as_none(fake: FakeObs, obs: ObsClient, clock):
    async def missing(_):
        return 604, "Replay buffer is not available.", None

    fake._do_GetReplayBufferStatus = missing
    w = await watch(obs, clock)
    assert w.last["replay"] is None


# Mic Guard


async def test_talking_while_muted_alerts_once(fake: FakeObs, obs: ObsClient, clock: Clock):
    w = await watch(obs, clock)
    await fake.set_muted(MIC, True)
    await settle(obs)
    await feed(fake, obs, clock, 1.0, QUIET)
    assert w.alerts == []
    await feed(fake, obs, clock, 3.0, LOUD)
    assert w.alerts == [{"v": 1, "type": "alert", "kind": "mic_guard", "text": TALKING_WHILE_MUTED}]
    await feed(fake, obs, clock, 2.0, QUIET)
    await feed(fake, obs, clock, 3.0, LOUD)
    assert len(w.alerts) == 1  # still showing; not raised twice


async def test_unmuting_clears_the_alert(fake: FakeObs, obs: ObsClient, clock: Clock):
    w = await watch(obs, clock)
    await fake.set_muted(MIC, True)
    await feed(fake, obs, clock, 3.0, LOUD)
    await fake.set_muted(MIC, False)
    await settle(obs)
    assert w.alerts[-1] == {"v": 1, "type": "alert_clear", "kind": "mic_guard"}
    assert w.live.alerts == {}


async def test_meant_it_stays_quiet_until_the_next_mute(fake: FakeObs, obs: ObsClient, clock):
    w = await watch(obs, clock)
    await fake.set_muted(MIC, True)
    await feed(fake, obs, clock, 3.0, LOUD)
    w.live.meant_it()
    assert w.alerts[-1]["type"] == "alert_clear"
    await feed(fake, obs, clock, 2.0, QUIET)
    await feed(fake, obs, clock, 3.0, LOUD)
    assert w.alerts[-1]["type"] == "alert_clear"
    await fake.set_muted(MIC, False)
    await fake.set_muted(MIC, True)
    await feed(fake, obs, clock, 3.0, LOUD)
    assert w.alerts[-1]["kind"] == "mic_guard" and w.alerts[-1]["type"] == "alert"


async def test_talking_with_the_mic_on_is_fine(fake: FakeObs, obs: ObsClient, clock: Clock):
    w = await watch(obs, clock)
    await feed(fake, obs, clock, 5.0, LOUD)
    assert w.alerts == []


async def test_mic_guard_can_be_switched_off(fake: FakeObs, obs: ObsClient, clock: Clock):
    w = await watch(obs, clock, on=False)
    await fake.set_muted(MIC, True)
    await feed(fake, obs, clock, 4.0, LOUD)
    assert w.alerts == []


async def test_a_silent_mic_while_live_gets_a_calm_warning(fake: FakeObs, obs: ObsClient, clock):
    w = await watch(obs, clock, silent_minutes=1)
    await fake.set_output("stream", True)
    await settle(obs)
    await feed(fake, obs, clock, 59.0, 0.0)
    assert w.alerts == []
    await feed(fake, obs, clock, 2.0, 0.0)
    assert w.alerts[-1]["kind"] == "silent_mic"
    assert "silent for 1 minute." in w.alerts[-1]["text"]
    await feed(fake, obs, clock, 0.1, LOUD)
    assert w.alerts[-1] == {"v": 1, "type": "alert_clear", "kind": "silent_mic"}


async def test_a_silent_mic_off_air_or_muted_is_fine(fake: FakeObs, obs: ObsClient, clock):
    w = await watch(obs, clock, silent_minutes=1)
    await feed(fake, obs, clock, 70.0, 0.0)  # not live
    await fake.set_output("stream", True)
    await fake.set_muted(MIC, True)
    await feed(fake, obs, clock, 70.0, 0.0)  # live, but muted on purpose
    assert [a["kind"] for a in w.alerts if a["type"] == "alert"] == []
