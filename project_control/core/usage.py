"""Which keys get pressed, counted on the laptop only (module 25: learns your favourites).

Counts are per deck and per key (its label and what it does), with the day of the last
press, in usage.json next to the settings. Nothing else is kept: no times of day, no order,
nothing about what was on screen, and it never leaves the laptop. "Forget" deletes it.

From the counts come suggestions, never changes: put the most-used keys first, and tuck
keys nobody pressed for two weeks into a folder. The person decides; nothing moves alone.
"""

from __future__ import annotations

import json
import time
from collections.abc import Callable
from dataclasses import replace
from pathlib import Path
from typing import Any

from project_control.core.settings import MAX_KEYS_PER_PAGE, Key, Page, Profile
from project_control.utils.files import write_whole_file

SAVE_EVERY = 30.0  # seconds: a burst of taps is one write
QUIET_DAYS = 14  # a key not pressed for this long, while others were, is "less used"
TOP = 4  # how many favourites go first
MIN_DECK_PRESSES = 30  # a deck pressed fewer times than this has nothing to suggest yet
MIN_KEY_PRESSES = 5  # a favourite is a key pressed at least this often
DAY = 86400


def signature(key: Key) -> str:
    """A key, recognised by its label and what it does, wherever it moves on the deck."""
    steps = [step.to_dict() for step in key.steps]
    return json.dumps([key.label, steps], sort_keys=True)


class Usage:
    def __init__(self, path: Path | None, clock: Callable[[], float] = time.time):
        self.path = path
        self._clock = clock
        self.counts: dict[str, dict[str, dict[str, Any]]] = {}
        self.since = clock()
        self._saved_at = 0.0
        self._dirty = False
        if path is not None:
            self._read()

    def _read(self) -> None:
        try:
            data = json.loads(self.path.read_text(encoding="utf-8"))
        except (OSError, ValueError):
            return
        if isinstance(data, dict) and isinstance(data.get("decks"), dict):
            self.counts = {
                deck: {sig: entry for sig, entry in keys.items() if isinstance(entry, dict)}
                for deck, keys in data["decks"].items()
                if isinstance(keys, dict)
            }
            since = data.get("since")
            self.since = float(since) if isinstance(since, int | float) else self.since

    def count(self, deck: str, key: Key) -> None:
        entry = self.counts.setdefault(deck, {}).setdefault(signature(key), {"n": 0})
        entry["n"] = int(entry.get("n", 0)) + 1
        entry["day"] = int(self._clock() // DAY)
        self._dirty = True
        if self._clock() - self._saved_at >= SAVE_EVERY:
            self.save()

    def save(self) -> None:
        if self.path is None or not self._dirty:
            return
        data = {"version": 1, "since": self.since, "decks": self.counts}
        write_whole_file(self.path, json.dumps(data, indent=1) + "\n")
        self._saved_at = self._clock()
        self._dirty = False

    def forget(self) -> None:
        self.counts = {}
        self.since = self._clock()
        self._dirty = True
        self.save()

    def presses(self, deck: str, key: Key) -> int:
        return int(self.counts.get(deck, {}).get(signature(key), {}).get("n", 0))

    def last_day(self, deck: str, key: Key) -> int | None:
        day = self.counts.get(deck, {}).get(signature(key), {}).get("day")
        return int(day) if isinstance(day, int | float) else None

    # Suggestions

    def favourites(self, profile: Profile) -> list[Key]:
        """The most-pressed keys of a deck's own pages, if they aren't first already.

        Rarely, on purpose: only after many presses, and never scene keys. Switching scenes
        is pressed all through a stream, and their order follows OBS's own list.
        """
        keys = [
            key
            for page in profile.pages
            for key in page.keys
            if not key.is_folder and not _switches_scene(key)
        ]
        total = sum(self.presses(profile.name, key) for page in profile.pages for key in page.keys)
        if total < MIN_DECK_PRESSES:
            return []  # not enough to go on yet
        used = sorted(
            (key for key in keys if self.presses(profile.name, key) >= MIN_KEY_PRESSES),
            key=lambda key: -self.presses(profile.name, key),
        )[:TOP]
        if len(used) < 2:
            return []  # not enough to go on yet
        first = list(profile.pages[0].keys[: len(used)])
        if all(key in first for key in used):
            return []  # already where the thumb is
        return used

    def less_used(self, profile: Profile) -> list[Key]:
        """Keys not pressed for two weeks while the deck was in use, for a folder."""
        today = int(self._clock() // DAY)
        if today - int(self.since // DAY) < QUIET_DAYS:
            return []  # counting hasn't run long enough to say
        pressed_lately = any(
            (self.last_day(profile.name, key) or -1) >= today - QUIET_DAYS
            for page in profile.pages
            for key in page.keys
        )
        if not pressed_lately:
            return []  # the deck itself wasn't used: nothing to learn
        return [
            key
            for page in profile.pages
            for key in page.keys
            if not key.is_folder and (self.last_day(profile.name, key) or -1) < today - QUIET_DAYS
        ]


def _switches_scene(key: Key) -> bool:
    return any(step.do in ("scene", "vertical.scene") for step in key.steps)


def favourites_first(profile: Profile, favourites: list[Key]) -> Profile:
    """The deck with these keys moved to the start of its first page, in this order."""
    moving = {id(key) for key in favourites}  # these very keys, even if another is alike
    pages = [
        replace(page, keys=tuple(k for k in page.keys if id(k) not in moving))
        for page in profile.pages
    ]
    first = pages[0]
    keys = (*favourites, *first.keys)
    pages[0] = replace(first, keys=keys[:MAX_KEYS_PER_PAGE])
    if len(keys) > MAX_KEYS_PER_PAGE:  # a full page: the last ones start a new page
        pages.insert(1, Page(f"{first.name} 2", keys[MAX_KEYS_PER_PAGE:]))
    return replace(profile, pages=tuple(pages))


def into_folder(profile: Profile, keys: list[Key], name: str = "Less used") -> Profile:
    """The deck with these keys moved into one folder, at the end of the first page."""
    moving = {id(key) for key in keys}
    pages = [
        replace(page, keys=tuple(k for k in page.keys if id(k) not in moving))
        for page in profile.pages
    ]
    size = MAX_KEYS_PER_PAGE
    chunks = [tuple(keys[i : i + size]) for i in range(0, len(keys), size)][:10]
    inside = tuple(
        Page(name if i == 0 else f"{name} {i + 1}", chunk) for i, chunk in enumerate(chunks)
    )
    folder = Key.folder_of(name, inside, "folder")
    if len(pages[0].keys) < MAX_KEYS_PER_PAGE:
        pages[0] = replace(pages[0], keys=(*pages[0].keys, folder))
    else:
        pages.insert(1, Page(name, (folder,)))
    return replace(profile, pages=tuple(pages))
