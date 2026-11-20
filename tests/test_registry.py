"""The action registry: every kind of action is defined once and works everywhere."""

import pytest

from project_control.core.actions import ActionRunner, FakeLaptop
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
    assert LAPTOP_ONLY == {"hotkey", "app", "website"}
    assert PANIC_ACTIONS == {"scene", "mute", "unmute", "hide", "show"}


def test_the_editor_never_sees_hidden_fields():
    for kind in action_types():
        assert all(field["kind"] != "hidden" for field in kind["fields"])
