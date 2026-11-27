"""The phone's Levels: the mic's and desktop audio's volume and mute, as OBS confirms them.

The sliders sit where OBS's own mixer faders sit (core/levels.py), and the phone can only
ever reach these two sources, never name another.
"""

import pytest

from project_control.core.actions import FakeLaptop
from project_control.core.deckgen import build_deck
from project_control.core.hub import Hub
from project_control.core.levels import fader_db, fader_percent
from project_control.core.live import Live
from project_control.core.settings import MicGuardSettings
from project_control.obs import Events, ObsClient
from project_control.obs.fake import FakeObs

MIC = "Mic/Aux"
DESKTOP = "Desktop Audio"


@pytest.mark.parametrize(("db", "percent"), [(0.0, 100), (-100.0, 0), (-96.0, 0), (12.0, 100)])
def test_the_ends_of_the_fader(db: float, percent: int):
    assert fader_percent(db) == percent


def test_the_middle_of_the_fader_is_where_obs_puts_it():
    assert round(fader_db(50), 1) == -18.7  # OBS's log fader: 6 dB offset, 96 dB range
    assert fader_db(0) == -100.0 and fader_db(100) == 0.0


@pytest.mark.parametrize("percent", range(0, 101, 5))
def test_every_step_comes_back_as_itself(percent: int):
    assert fader_percent(fader_db(percent)) == percent


def test_the_fader_only_goes_up_with_the_volume():
    steps = [fader_percent(db / 2) for db in range(-200, 1)]
    assert steps == sorted(steps)


@pytest.fixture
async def fake():
    async with FakeObs() as server:
        yield server


@pytest.fixture
async def live(fake: FakeObs):
    events = Events.GENERAL | Events.SCENES | Events.INPUTS | Events.OUTPUTS
    async with ObsClient(fake.host, fake.port, events=events) as client:
        states: list[dict] = []
        watched = Live(client, MicGuardSettings(), on_state=states.append, on_alert=lambda _: None)
        await watched.start()
        yield fake, client, watched, states


async def settle(client: ObsClient) -> None:
    await client.call("GetVersion")  # events come before the answer to a later request


def levels(state: dict) -> dict[str, dict]:
    return {row["which"]: row for row in state["levels"]}


async def test_levels_follow_obs_volumes_and_mutes(live):
    fake, client, _, states = live
    assert levels(states[-1])["desktop"]["volume"] == 100
    await client.call("SetInputVolume", {"inputName": DESKTOP, "inputVolumeDb": -18.74})
    await fake.set_muted(DESKTOP, True)
    await settle(client)
    rows = levels(states[-1])
    assert rows["desktop"] == {"which": "desktop", "name": DESKTOP, "muted": True, "volume": 50}
    # Real OBS sends silence with no dB at all (JSON has no minus infinity)
    silent = {"inputName": MIC, "inputVolumeMul": 0.0, "inputVolumeDb": None}
    await fake.emit("InputVolumeChanged", silent, Events.INPUTS)
    await settle(client)
    assert levels(states[-1])["mic"]["volume"] == 0


async def test_a_renamed_desktop_keeps_its_slider(live):
    fake, client, _, states = live
    await fake.rename_input(DESKTOP, "PC sound")
    await settle(client)
    assert levels(states[-1])["desktop"]["name"] == "PC sound"
    assert levels(states[-1])["desktop"]["volume"] == 100


async def test_no_desktop_audio_means_no_second_slider():
    async with FakeObs(inputs=(("Mic/Aux", "wasapi_input_capture"),)) as fake:
        async with ObsClient(fake.host, fake.port) as client:
            states: list[dict] = []
            watched = Live(
                client, MicGuardSettings(), on_state=states.append, on_alert=lambda _: None
            )
            await watched.start()
            assert [row["which"] for row in states[-1]["levels"]] == ["mic"]


@pytest.fixture
async def hub(fake: FakeObs):
    hub = Hub(build_deck(fake.scenes, mic=MIC, camera="Webcam", replay=True), FakeLaptop())
    obs = ObsClient(fake.host, fake.port)
    await obs.connect()
    await hub.attach(obs)
    yield fake, hub
    await obs.close()


async def level(hub: Hub, **fields) -> dict:
    return await hub.handle({"v": 1, "type": "level", "n": 1, **fields})


async def test_a_slider_sets_the_volume_and_obs_confirms_it(hub):
    fake, h = hub
    answer = await level(h, which="desktop", volume=50)
    assert answer["ok"] is True and answer["toast"] == ""  # a slider says nothing
    assert round(fake.volumes[DESKTOP], 1) == -18.7
    await settle(h.live.obs)
    assert levels(h.state_message())["desktop"]["volume"] == 50


async def test_the_mute_button_mutes_and_unmutes(hub):
    fake, h = hub
    assert (await level(h, which="desktop", mute=True))["ok"]
    assert fake.muted[DESKTOP] is True
    assert (await level(h, which="mic", mute=True))["ok"]
    assert fake.muted[MIC] is True
    assert (await level(h, which="mic", mute=False))["ok"]
    assert fake.muted[MIC] is False


@pytest.mark.parametrize(
    "fields",
    [
        {"which": "Webcam", "volume": 50},  # never a source the phone names itself
        {"which": "desktop", "volume": 101},
        {"which": "desktop", "volume": -1},
        {"which": "desktop", "volume": "50"},
        {"which": "desktop", "volume": True},
        {"which": "desktop", "volume": 50.5},
        {"which": "desktop"},
        {"which": ["mic"], "volume": 50},
    ],
)
async def test_anything_else_is_refused_and_obs_is_not_asked(hub, fields: dict):
    fake, h = hub
    fake.requests.clear()
    answer = await level(h, **fields)
    assert answer["ok"] is False and answer["toast"]
    assert not [name for name, _ in fake.requests if name.startswith("SetInput")]


async def test_with_obs_closed_the_slider_says_so(hub):
    fake, h = hub
    h.detach("OBS is closed")
    answer = await level(h, which="mic", volume=40)
    assert answer == {"v": 1, "type": "ack", "n": 1, "ok": False, "toast": "OBS is closed"}
