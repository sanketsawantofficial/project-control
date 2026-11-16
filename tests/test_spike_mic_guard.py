"""Stage 1, test 3, run against the stand-in OBS with a pretend streamer."""

import pytest

from project_control.obs import Events, ObsClient
from project_control.obs.fake import FakeObs
from spikes import _common, mic_guard
from spikes._common import Stop

# Short times so the tests take seconds, not minutes.
FAST = [
    "--calibrate-seconds",
    "0.6",
    "--quiet-seconds",
    "0.3",
    "--window",
    "1.0",
    "--needed",
    "0.4",
]


async def no_questions(_prompt: str) -> str:
    return ""


@pytest.fixture
def fakes(monkeypatch):
    """Remember every stand-in OBS the scripts start, so tests can look inside."""
    made: list[FakeObs] = []

    class Remembered(FakeObs):
        def __init__(self, *args, **kwargs):
            super().__init__(*args, **kwargs)
            made.append(self)

    monkeypatch.setattr(_common, "FakeObs", Remembered)
    return made


async def test_talking_while_muted_is_caught_and_the_mic_is_put_back(fakes):
    said: list[str] = []
    args = mic_guard.parse_arguments(["--fake-obs", "--tries", "1", "--talk-seconds", "1.2", *FAST])
    results = await mic_guard.run(args, no_questions, said.append)
    assert results.get("Microphone in OBS") == "Mic/Aux"
    assert results.get("OBS's meter shows a level while the mic is muted") == "yes"
    assert results.get("Tries of talking while muted that were caught") == "1 of 1"
    assert results.get("Target (all caught, each within 4 s)") == "met"
    assert fakes[0].muted["Mic/Aux"] is False  # back to how it was
    assert ("SetInputMute", {"inputName": "Mic/Aux", "inputMuted": True}) in fakes[0].requests
    assert any("TALK" in line for line in said)


async def test_typing_noise_raises_no_false_alarm(fakes):
    args = mic_guard.parse_arguments(["--fake-obs", "--noise", "0.015", *FAST])
    results = await mic_guard.run(args, no_questions, lambda _line: None)
    assert results.get("False alarms in 0.015 minutes of noise") == "0"
    assert results.get("Target (no false alarms)") == "met"


async def test_a_meter_that_stays_at_zero_is_reported_not_guessed(fakes, monkeypatch):
    monkeypatch.setattr(mic_guard.Pretender, "VOICE", 0.0)
    monkeypatch.setattr(mic_guard.Pretender, "ROOM", 0.0)
    said: list[str] = []
    args = mic_guard.parse_arguments(["--fake-obs", "--tries", "1", *FAST])
    results = await mic_guard.run(args, no_questions, said.append)
    assert results.get("OBS's meter shows a level while the mic is muted") == "no"
    assert results.get("Mic Guard can use this").startswith("no")
    assert results.get("Tries of talking while muted that were caught") is None
    assert fakes[0].muted["Mic/Aux"] is False


async def test_choosing_the_microphone():
    async def pick_second(_prompt: str) -> str:
        return "2"

    async with FakeObs() as fake:
        async with ObsClient(fake.host, fake.port, events=Events.NONE) as obs:
            quiet = lambda _line: None  # noqa: E731
            assert await mic_guard.choose_mic(obs, None, no_questions, quiet) == "Mic/Aux"
            assert await mic_guard.choose_mic(obs, "Webcam", no_questions, quiet) == "Webcam"
            with pytest.raises(Stop, match="no input called"):
                await mic_guard.choose_mic(obs, "Nope", no_questions, quiet)
    async with FakeObs(mic="") as fake:  # OBS has no main Mic/Aux set
        async with ObsClient(fake.host, fake.port, events=Events.NONE) as obs:
            assert await mic_guard.choose_mic(obs, None, pick_second, quiet) == "Mic/Aux"
            with pytest.raises(Stop, match="wasn't one of the numbers"):
                await mic_guard.choose_mic(obs, None, no_questions, quiet)


async def test_the_meter_listens_to_one_input_only():
    async with FakeObs() as fake:
        fake.levels["Desktop Audio"] = 0.5
        fake.levels["Mic/Aux"] = 0.1
        async with ObsClient(fake.host, fake.port, events=Events.INPUT_VOLUME_METERS) as obs:
            meter = mic_guard.Meter(obs, "Mic/Aux")
            assert await meter.wait_for_a_reading(timeout=0.1) is False
            await fake.send_meters()
            assert await meter.wait_for_a_reading(timeout=1) is True
    assert [round(level) for _, level in meter.readings] == [-20]
