"""Module 17, the rest: two-way keys. One tap runs the first job, the next the second."""

import pytest

from project_control.core.actions import FakeLaptop
from project_control.core.hub import Hub
from project_control.core.settings import (
    Action,
    Key,
    Page,
    Settings,
    SettingsError,
    leaf_keys,
    parse,
)


def two_way() -> Key:
    second = Key("Unmute Discord", Action("media", {"key": "next"}), "mic")
    return Key("Mute Discord", Action("media", {"key": "play_pause"}), "micOff", second=second)


def settings() -> Settings:
    return Settings.of((Page("Main", (two_way(),)),))


def test_a_two_way_key_is_kept_in_the_settings_file():
    data = settings().to_dict()
    key = data["profiles"][0]["pages"][0]["keys"][0]
    assert key["second"] == {
        "label": "Unmute Discord",
        "icon": "mic",
        "action": {"do": "media", "key": "next"},
    }
    assert parse(data) == settings()
    assert [k.label for k in leaf_keys(settings().pages)] == ["Mute Discord", "Unmute Discord"]


@pytest.mark.parametrize(
    "second",
    [
        {"label": "X", "folder": [{"name": "In", "keys": []}]},
        {
            "label": "X",
            "action": {"do": "lock"},
            "second": {"label": "Y", "action": {"do": "lock"}},
        },
        "lock",
    ],
)
def test_a_second_job_is_an_action_or_steps_only(second):
    data = settings().to_dict()
    data["profiles"][0]["pages"][0]["keys"][0]["second"] = second
    with pytest.raises(SettingsError):
        parse(data)


async def test_taps_take_turns_and_the_phone_is_told_what_comes_next():
    laptop = FakeLaptop()
    hub = Hub(settings(), laptop)
    info = hub.deck_message()["pages"][0]["keys"][0]
    assert info["label"] == "Mute Discord" and info["second"]["label"] == "Unmute Discord"
    assert hub.state_message()["second"] == []
    assert (await hub.press(hub.deck_id, "0.0")).ok
    assert hub.state_message()["second"] == ["0.0"]  # next tap: the second job
    assert (await hub.press(hub.deck_id, "0.0")).ok
    assert hub.state_message()["second"] == []
    assert laptop.calls == [("media", "play_pause"), ("media", "next")]


async def test_a_failed_tap_keeps_its_turn():
    laptop = FakeLaptop(fail={"media": "No music app"})
    hub = Hub(settings(), laptop)
    assert not (await hub.press(hub.deck_id, "0.0")).ok
    assert hub.state_message()["second"] == []
