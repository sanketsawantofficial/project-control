"""Module 18, the rest: the laptop's microphone muted for every app (Windows' own mute)."""

from project_control.core.actions import ActionRunner, FakeLaptop
from project_control.core.registry import REGISTRY
from project_control.core.settings import Action
from project_control.system.laptop import OtherComputer


async def test_the_key_says_what_windows_read_back():
    laptop = FakeLaptop()
    runner = ActionRunner(None, laptop)  # no OBS needed
    first = await runner.run(Action("mic.all.toggle"))
    assert first.ok and first.text == "Mic muted for every app"
    again = await runner.run(Action("mic.all.toggle"))
    assert again.text == "Mic on for every app"
    assert (await runner.run(Action("mic.all.mute"))).text == "Mic muted for every app"
    assert (await runner.run(Action("mic.all.mute"))).text == "Mic muted for every app"
    assert (await runner.run(Action("mic.all.unmute"))).text == "Mic on for every app"
    assert laptop.calls == [
        ("mic_everywhere", "toggle"),
        ("mic_everywhere", "toggle"),
        ("mic_everywhere", "mute"),
        ("mic_everywhere", "mute"),
        ("mic_everywhere", "unmute"),
    ]


async def test_no_microphone_is_said_plainly():
    runner = ActionRunner(None, FakeLaptop(mic_muted=None))
    outcome = await runner.run(Action("mic.all.toggle"))
    assert not outcome.ok and outcome.text == "No microphone on this laptop"


async def test_other_computers_say_windows_only():
    outcome = await ActionRunner(None, OtherComputer()).run(Action("mic.all.mute"))
    assert not outcome.ok and "Windows only" in outcome.text


def test_the_editor_offers_it_without_obs():
    for name in ("mic.all.toggle", "mic.all.mute", "mic.all.unmute"):
        kind = REGISTRY[name]
        assert kind.pack == "laptop" and not kind.needs_obs and not kind.fields
