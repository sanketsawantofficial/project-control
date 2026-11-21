"""Saving decks to a file, and adding decks from one (module 20).

The file is plain JSON a person can read: the app that made it, when, and the decks
with their pages and keys, exactly as the settings file holds them. Panic, Mic Guard
and paired phones are never in it: they belong to one laptop.

Adding decks always starts with a look at the file (`read_decks`): what would be added,
under which names, and, said plainly, which keys run things on this laptop or use files
it doesn't have. Nothing is added until the person says so, and nothing ever runs.
"""

from __future__ import annotations

import json
import os
from collections.abc import Callable
from dataclasses import dataclass
from datetime import UTC, datetime
from typing import Any

from project_control import APP_NAME, __version__
from project_control.core.settings import (
    MAX_PROFILES,
    Profile,
    Settings,
    leaf_keys,
    parse_profiles,
    upgrade_v1,
)

KIND = "decks"
FORMAT = 1  # the file's own version; a newer one is refused, never half-read
MAX_FILE_BYTES = 512_000
MAX_PROBLEMS = 5
# Steps that use a file on the laptop, and the field that names it
FILE_FIELDS = {"sound": "file", "app": "path", "file": "path", "folder": "path"}


def export_decks(settings: Settings, name: str | None = None) -> dict[str, Any]:
    """One deck, or all of them (name None), as a decks file's contents."""
    profiles = [p for p in settings.profiles if name is None or p.name == name]
    return {
        "kind": KIND,
        "format": FORMAT,
        "app": APP_NAME,
        "appVersion": __version__,
        "exported": datetime.now(UTC).strftime("%Y-%m-%dT%H:%M:%SZ"),
        "decks": [profile.to_dict() for profile in profiles],
    }


def file_name(name: str | None) -> str:
    """A name for the saved file, safe on Windows."""
    base = f"{name} deck" if name else "All decks"
    return "".join("_" if c in '<>:"/\\|?*' else c for c in base).strip() + ".json"


@dataclass(frozen=True)
class Incoming:
    """What a decks file would add, before anything is added."""

    decks: tuple[Profile, ...] = ()  # named as they will be here
    renamed: tuple[tuple[str, str], ...] = ()  # (name in the file, name here)
    problems: tuple[str, ...] = ()  # the file can't be used
    runs_things: tuple[str, ...] = ()  # keys that choose what to open, type or press
    missing_files: tuple[str, ...] = ()  # keys whose files aren't on this laptop
    replaces_blank: bool = False  # the unused empty deck makes way

    @property
    def ok(self) -> bool:
        return not self.problems and bool(self.decks)

    def summary(self) -> dict[str, Any]:
        return {
            "ok": self.ok,
            "decks": [
                {
                    "name": deck.name,
                    "pages": len(deck.pages),
                    "keys": sum(1 for _ in leaf_keys(deck.every_page)),
                }
                for deck in self.decks
            ],
            "renamed": [{"from": old, "to": new} for old, new in self.renamed],
            "problems": list(self.problems),
            "runsThings": list(self.runs_things),
            "missingFiles": list(self.missing_files),
            "replacesBlank": self.replaces_blank,
        }


def read_decks(
    text: str, settings: Settings, exists: Callable[[str], bool] = os.path.exists
) -> Incoming:
    """Check a decks file and work out what adding it would do. Adds nothing."""
    if len(text.encode("utf-8")) > MAX_FILE_BYTES:
        return Incoming(problems=("This file is too big to be a decks file.",))
    try:
        data = json.loads(text)
    except ValueError:
        return Incoming(problems=("This isn't a decks file: it isn't JSON.",))
    raw, refusal = _raw_decks(data)
    if refusal:
        return Incoming(problems=(refusal,))
    problems: list[str] = []
    decks = parse_profiles(raw, problems)
    if problems:
        return Incoming(problems=tuple(problems[:MAX_PROBLEMS]))

    blank = len(settings.profiles) == 1 and not any(
        page.keys for page in settings.profiles[0].pages
    )
    keeping = () if blank else settings.profiles
    if len(keeping) + len(decks) > MAX_PROFILES:
        return Incoming(
            problems=(
                f"That would make {len(keeping) + len(decks)} decks; the most is "
                f"{MAX_PROFILES}. Remove some first.",
            )
        )
    taken = {profile.name.lower() for profile in keeping}
    named, renamed = [], []
    for deck in decks:
        name = free_name(deck.name, taken)
        taken.add(name.lower())
        if name != deck.name:
            renamed.append((deck.name, name))
        # Pages and bottom-bar keys come; when a deck switches by itself stays per laptop.
        named.append(Profile(name, deck.pages, bar=deck.bar))

    runs, missing = [], []
    for deck in named:
        for key in leaf_keys(deck.every_page):  # the keys inside folders too
            where = f"{key.label} ({deck.name})"
            # An app, file, website, text or shortcut of the file's choosing. Fixed
            # controls (Teams: mute, Lock) name nothing, so they're not listed.
            if any(step.laptop_only and step.fields for step in key.steps):
                runs.append(where)
            for step in key.steps:
                field = FILE_FIELDS.get(step.do)
                if field and not exists(step.fields[field]):
                    missing.append(where)
                    break
    return Incoming(
        decks=tuple(named),
        renamed=tuple(renamed),
        runs_things=tuple(runs),
        missing_files=tuple(missing),
        replaces_blank=blank,
    )


def _raw_decks(data: Any) -> tuple[Any, str]:
    """The list of decks in a decks file, a settings file, or an old settings file."""
    if not isinstance(data, dict):
        return None, "This isn't a decks file."
    if data.get("kind") == KIND:
        version = data.get("format")
        if isinstance(version, int) and version > FORMAT:
            return None, "This file comes from a newer version of the app. Update it first."
        return data.get("decks"), ""
    if "profiles" in data:  # a whole settings.json
        return data["profiles"], ""
    if data.get("version") == 1 and "pages" in data:  # a settings.json from before decks
        return upgrade_v1(data)["profiles"], ""
    return None, "This file has no decks in it."


def free_name(name: str, taken: set[str]) -> str:
    """The name, or the name with the first free number after it: "Meetings 2"."""
    if name.lower() not in taken:
        return name
    number = 2
    while f"{name[:36]} {number}".lower() in taken:  # names stay within 40 characters
        number += 1
    return f"{name[:36]} {number}"
