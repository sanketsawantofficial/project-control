"""The action registry: every kind of action is defined once and works everywhere."""

import pytest

from project_control.core.actions import ActionRunner, FakeLaptop, Outcome
from project_control.core.registry import (
    LAPTOP_ONLY,
    PACKS,
    PANIC_ACTIONS,
    REGISTRY,
    action_types,
)
from project_control.core.settings import Action
from project_control.obs import ObsClient
from project_control.obs.fake import FakeObs

SAMPLE = {
    "scene": "Gameplay",
    "source": "Mic/Aux",
    "file": "C:/Sounds/horn.wav",
    "path": "C:/Apps/x.exe",
    "url": "https://example.com",
    "keys": "ctrl+shift+m",
    "text": "hello",
    "seconds": "0.1",
    "vscene": "Vertical main",
    "filter": "Noise Suppression",
}


def sample_action(kind) -> Action:
    fields = {}
    for spec in kind.fields:
        if not spec.required:
            continue
        fields[spec.name] = spec.choices[0] if spec.choices else SAMPLE[spec.kind]
    return Action(kind.id, fields)


@pytest.mark.parametrize("kind", list(REGISTRY.values()), ids=list(REGISTRY))
async def test_every_action_in_the_registry_can_run(kind):
    async with FakeObs() as fake:
        async with ObsClient(fake.host, fake.port) as obs:
            outcome = await ActionRunner(obs, FakeLaptop()).run(sample_action(kind))
    assert "can't do" not in outcome.text, f"{kind.id} has no handler in actions.py"


def test_every_action_belongs_to_a_known_pack_and_has_words():
    for kind in REGISTRY.values():
        assert kind.pack in PACKS and kind.label and kind.icon


def test_the_rules_come_from_the_registry():
    assert {"hotkey", "app", "website", "text", "folder", "file", "lock"} <= LAPTOP_ONLY
    # Every micro control presses keys on the laptop: a phone may never create one.
    assert all(kind.id in LAPTOP_ONLY for kind in REGISTRY.values() if kind.keys)
    assert PANIC_ACTIONS == {"scene", "mute", "unmute", "hide", "show"}


def test_every_micro_control_shortcut_is_one_we_can_press():
    from project_control.system.laptop import parse_keys

    for kind in REGISTRY.values():
        if kind.keys:
            assert parse_keys(kind.keys), kind.id


def test_every_icon_the_registry_names_can_be_drawn():
    import re
    from pathlib import Path

    icons = (
        Path(__file__).resolve().parent.parent / "project_control/ui/phone/icons.js"
    ).read_text()
    have = set(re.findall(r"^  '?([A-Za-z]+)'?:", icons, re.M))
    missing = sorted({kind.icon for kind in REGISTRY.values()} - have)
    assert not missing, f"add these to ui/phone/icons.js: {missing}"


async def test_a_micro_control_brings_its_app_forward_then_presses():
    laptop = FakeLaptop()
    outcome = await ActionRunner(None, laptop).run(Action("teams.mute", {}))
    assert outcome.ok and outcome.text == "Teams: mute on/off"
    assert laptop.calls == [("focus_app", "ms-teams.exe,teams.exe"), ("hotkey", "ctrl+shift+m")]


async def test_a_micro_control_says_when_its_app_isnt_open():
    laptop = FakeLaptop(open_apps=())
    outcome = await ActionRunner(None, laptop).run(Action("zoom.mute", {}))
    assert outcome == Outcome(False, "Zoom isn't open")
    assert ("hotkey", "alt+a") not in laptop.calls  # nothing pressed into the wrong window


async def test_discord_keys_need_no_window():
    laptop = FakeLaptop(open_apps=())
    assert (await ActionRunner(None, laptop).run(Action("discord.mute", {}))).ok
    assert laptop.calls == [("hotkey", "ctrl+shift+m")]


@pytest.mark.parametrize(
    ("action", "call"),
    [
        (Action("text", {"text": "Thanks for the follow"}), ("type_text", "Thanks for the follow")),
        (Action("folder", {"path": "C:/Clips"}), ("open_app", "C:/Clips")),
        (Action("lock", {}), ("lock", "")),
    ],
)
async def test_laptop_actions_work_without_obs(action, call):
    laptop = FakeLaptop()
    assert (await ActionRunner(None, laptop).run(action)).ok
    assert laptop.calls == [call]


def test_the_editor_never_sees_hidden_fields():
    for kind in action_types():
        assert all(field["kind"] != "hidden" for field in kind["fields"])
