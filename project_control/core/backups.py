"""Deck backups: copies of the settings file, kept on this laptop.

Two kinds (owner, 22 November 2026):

- **One automatic backup**, replaced as you work: before the settings are saved, the file
  as it was is copied over it, at most once every half hour, so it holds your decks from
  before the latest round of changes. Restore also replaces it first, so a Restore can be
  undone.
- **Your own backups**, made with Back up now, kept until you delete them (up to 50).

Settings › Backups lists them, newest first, each with Restore and Delete.
"""

from __future__ import annotations

import json
import time
from collections.abc import Callable
from dataclasses import dataclass
from pathlib import Path
from typing import Any

from project_control.core.settings import Settings, parse
from project_control.utils.files import write_whole_file

EVERY_SECONDS = 30 * 60
AUTO = "automatic.json"
MANUAL_PREFIX = "saved "
MANUAL_KEEP = 50
OLD_PREFIX = "settings "  # versions before 0.19 kept up to ten automatic copies


@dataclass(frozen=True)
class Backup:
    name: str  # the file's name: its id for Restore and Delete
    at: float  # when it was made (seconds since 1970)
    decks: int
    keys: int
    automatic: bool

    def info(self) -> dict[str, Any]:
        return {
            "id": self.name,
            "at": int(self.at),
            "decks": self.decks,
            "keys": self.keys,
            "automatic": self.automatic,
        }


class Backups:
    def __init__(
        self,
        folder: Path,
        settings_file: Path,
        clock: Callable[[], float] = time.time,
    ):
        self.folder = folder
        self.settings_file = settings_file
        self.clock = clock
        self._tidy_old()

    def _tidy_old(self) -> None:
        """Older versions kept ten automatic copies: the newest becomes the one automatic
        backup, the rest go."""
        if not self.folder.is_dir():
            return
        old = sorted(self.folder.glob(f"{OLD_PREFIX}*.json"), reverse=True)
        if not old:
            return
        auto = self.folder / AUTO
        try:
            if not auto.exists():
                old[0].replace(auto)
                old = old[1:]
            for path in old:
                path.unlink()
        except OSError:
            pass  # tried again next start

    def _manual(self) -> list[Path]:
        if not self.folder.is_dir():
            return []
        return sorted(self.folder.glob(f"{MANUAL_PREFIX}*.json"), reverse=True)  # newest first

    def _all(self) -> list[Path]:
        auto = self.folder / AUTO
        return ([auto] if auto.is_file() else []) + self._manual()

    def _current(self) -> str | None:
        try:
            return self.settings_file.read_text(encoding="utf-8-sig")
        except OSError:
            return None  # nothing saved yet

    def before_save(self, force: bool = False) -> Path | None:
        """Replace the automatic backup with the settings as they are now, unless it was
        made less than half an hour ago (or `force`)."""
        text = self._current()
        if text is None:
            return None
        auto = self.folder / AUTO
        if auto.is_file() and not force:
            try:
                if self.clock() - auto.stat().st_mtime < EVERY_SECONDS:
                    return None
            except OSError:
                pass
        if auto.is_file() and _same(auto, text):
            return None  # nothing changed since
        self.folder.mkdir(parents=True, exist_ok=True)
        write_whole_file(auto, text)
        return auto

    def save_now(self) -> Path | None:
        """Back up now: a backup of your own, kept until you delete it. None when the
        newest one of yours already holds exactly these settings."""
        text = self._current()
        if text is None:
            return None
        mine = self._manual()
        if mine and _same(mine[0], text):
            return None
        self.folder.mkdir(parents=True, exist_ok=True)
        stamp = time.strftime("%Y-%m-%d %H-%M-%S", time.localtime(self.clock()))
        n = 1  # two in one second sort in order too
        while (target := self.folder / f"{MANUAL_PREFIX}{stamp} {n:02d}.json").exists():
            n += 1
        write_whole_file(target, text)
        for old in self._manual()[MANUAL_KEEP:]:
            try:
                old.unlink()
            except OSError:
                pass
        return target

    def list(self) -> list[Backup]:
        found = []
        for path in self._all():
            try:
                data = json.loads(path.read_text(encoding="utf-8-sig"))
                settings = parse(data)
                at = path.stat().st_mtime
            except (OSError, ValueError, TypeError, KeyError):
                continue
            keys = sum(len(page.keys) for profile in settings.profiles for page in profile.pages)
            found.append(Backup(path.name, at, len(settings.profiles), keys, path.name == AUTO))
        return found

    def _find(self, name: Any) -> Path | None:
        return next((p for p in self._all() if p.name == name), None)

    def read(self, name: Any) -> Settings | None:
        """The settings in one backup, or None if it isn't one of ours or won't read."""
        path = self._find(name)
        if path is None:
            return None
        try:
            return parse(json.loads(path.read_text(encoding="utf-8-sig")))
        except (OSError, ValueError, TypeError, KeyError):
            return None

    def delete(self, name: Any) -> bool:
        """Delete one backup, by the name the list gave. Never any other file."""
        path = self._find(name)
        if path is None:
            return False
        try:
            path.unlink()
        except OSError:
            return False
        return True


def _same(path: Path, text: str) -> bool:
    try:
        return path.read_text(encoding="utf-8-sig") == text
    except OSError:
        return False
