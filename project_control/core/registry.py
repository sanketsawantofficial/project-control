"""Every kind of action a key can run, defined once.

The settings checks, the deck editor's forms, the phone's icons and the rules (which
actions only the laptop may create, which may be Panic steps) all read from here. A new
action is one entry here, one handler in actions.py and a test.

Field kinds tell the editor what to show and the settings checks what to accept:
    text    any short text            scene   an OBS scene (picked from OBS's list)
    source  an OBS source             media   one of MEDIA_KEYS
    keys    a shortcut like ctrl+m    file    a file on this laptop
    path    an app on this laptop     url     a website (http or https only)
    cut     the word "cut"            hidden  kept, but not shown in the editor
"""

from __future__ import annotations

from dataclasses import dataclass, field
from typing import Any

MEDIA_KEYS = ("play_pause", "next", "previous", "volume_up", "volume_down", "volume_mute")

# Packs group actions in the editor's action library, in this order.
PACKS = {"obs": "OBS", "laptop": "This laptop"}


@dataclass(frozen=True)
class Field:
    name: str
    kind: str
    label: str
    required: bool = True
    choices: tuple[str, ...] = ()

    def to_dict(self) -> dict[str, Any]:
        data: dict[str, Any] = {"name": self.name, "kind": self.kind, "label": self.label}
        data["required"] = self.required
        if self.choices:
            data["choices"] = list(self.choices)
        return data


@dataclass(frozen=True)
class ActionType:
    id: str  # what the settings file stores as "do"
    pack: str
    label: str  # how the editor names it
    icon: str  # one of the outline icons the pages draw
    fields: tuple[Field, ...] = field(default=())
    laptop_only: bool = False  # runs something on the laptop: a phone may never create one
    panic: bool = False  # allowed as a Panic step (always ends in the same place)
    needs_obs: bool = True  # greyed out on the phone while OBS is closed
    hint: str = ""  # one plain sentence for the editor

    def to_dict(self) -> dict[str, Any]:
        return {
            "id": self.id,
            "pack": self.pack,
            "packLabel": PACKS[self.pack],
            "label": self.label,
            "icon": self.icon,
            "fields": [f.to_dict() for f in self.fields if f.kind != "hidden"],
            "laptopOnly": self.laptop_only,
            "needsObs": self.needs_obs,
            "hint": self.hint,
        }


# Fields used by several actions
_UUID = Field("uuid", "hidden", "OBS's own ID", required=False)  # follows renames
_SCENE = Field("name", "scene", "Scene")
_SOURCE = Field("source", "source", "Source")
_IN_SCENE = Field("scene", "scene", "In scene (blank: the scene on air)", required=False)

_TYPES = (
    # OBS
    ActionType(
        "scene",
        "obs",
        "Switch scene",
        "scene",
        (_SCENE, _UUID, Field("transition", "cut", "Transition", required=False)),
        panic=True,
    ),
    ActionType("mute.toggle", "obs", "Mute on/off", "mic", (_SOURCE, _UUID)),
    ActionType("mute", "obs", "Mute", "mic", (_SOURCE, _UUID), panic=True),
    ActionType("unmute", "obs", "Unmute", "mic", (_SOURCE, _UUID), panic=True),
    ActionType("show.toggle", "obs", "Show/hide a source", "eye", (_SOURCE, _UUID, _IN_SCENE)),
    ActionType("hide", "obs", "Hide a source", "eye", (_SOURCE, _UUID, _IN_SCENE), panic=True),
    ActionType("show", "obs", "Show a source", "eye", (_SOURCE, _UUID, _IN_SCENE), panic=True),
    ActionType(
        "replay.save", "obs", "Save a clip", "scissors", hint="Needs the replay buffer on in OBS."
    ),
    ActionType("record.toggle", "obs", "Recording on/off", "record"),
    ActionType("record.start", "obs", "Start recording", "record"),
    ActionType("record.stop", "obs", "Stop recording", "record"),
    ActionType("stream.start", "obs", "Go live", "stream"),
    ActionType(
        "stream.stop",
        "obs",
        "End stream (hold)",
        "stream",
        hint="On the phone this key needs a long press, so one tap can never end your stream.",
    ),
    # This laptop
    ActionType(
        "sound",
        "laptop",
        "Play a sound",
        "sound",
        (Field("file", "file", "Sound file on this laptop"),),
        needs_obs=False,
        hint="Plays on this laptop. Your sound files stay on this laptop.",
    ),
    ActionType(
        "media",
        "laptop",
        "Music control",
        "music",
        (Field("key", "media", "Music key", choices=MEDIA_KEYS),),
        needs_obs=False,
    ),
    ActionType(
        "hotkey",
        "laptop",
        "Press a shortcut",
        "keyboard",
        (Field("keys", "keys", "Shortcut, like ctrl+shift+m"),),
        laptop_only=True,
        needs_obs=False,
        hint="Pressed on this laptop. Only this laptop can set these keys.",
    ),
    ActionType(
        "app",
        "laptop",
        "Open an app",
        "app",
        (Field("path", "path", "App on this laptop"),),
        laptop_only=True,
        needs_obs=False,
        hint="Only this laptop can set keys that open apps. A phone never can.",
    ),
    ActionType(
        "website",
        "laptop",
        "Open a website",
        "globe",
        (Field("url", "url", "Website address"),),
        laptop_only=True,
        needs_obs=False,
    ),
)

REGISTRY: dict[str, ActionType] = {t.id: t for t in _TYPES}

LAPTOP_ONLY = frozenset(t.id for t in _TYPES if t.laptop_only)
PANIC_ACTIONS = frozenset(t.id for t in _TYPES if t.panic)
OFFLINE_ACTIONS = frozenset(t.id for t in _TYPES if not t.needs_obs)


def action_types() -> list[dict[str, Any]]:
    """The registry as the editor and the phone read it."""
    return [t.to_dict() for t in _TYPES]
