"""Automatic deck backups: copies of the settings file, kept on this laptop.

Before the settings are saved, the file as it was is copied into the backups folder, at
most once every half hour, so a run of small edits makes one backup, not fifty. The last
10 are kept. Settings › Backups lists them; Restore puts one back (the deck in use is
backed up first, so a Restore can be undone too).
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

KEEP = 10
EVERY_SECONDS = 30 * 60
PREFIX = "settings "


@dataclass(frozen=True)
class Backup:
    name: str  # the file's name: its id for Restore
    at: float  # when it was made (seconds since 1970)
    decks: int
    keys: int

    def info(self) -> dict[str, Any]:
        return {"id": self.name, "at": int(self.at), "decks": self.decks, "keys": self.keys}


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

    def _files(self) -> list[Path]:
        if not self.folder.is_dir():
            return []
        return sorted(self.folder.glob(f"{PREFIX}*.json"), reverse=True)  # newest first

    def before_save(self, force: bool = False) -> Path | None:
        """Copy the settings file as it is now, unless the last copy is recent."""
        try:
            text = self.settings_file.read_text(encoding="utf-8-sig")
        except OSError:
            return None  # nothing saved yet
        files = self._files()
        now = self.clock()
        if files and not force:
            try:
                if now - files[0].stat().st_mtime < EVERY_SECONDS:
                    return None
            except OSError:
                pass
        if files and _same(files[0], text):
            return None  # nothing changed since the last copy
        self.folder.mkdir(parents=True, exist_ok=True)
        stamp = time.strftime("%Y-%m-%d %H-%M-%S", time.localtime(now))
        n = 1  # two in one second sort in order too
        while (target := self.folder / f"{PREFIX}{stamp} {n:02d}.json").exists():
            n += 1
        write_whole_file(target, text)
        for old in self._files()[KEEP:]:
            try:
                old.unlink()
            except OSError:
                pass
        return target

    def list(self) -> list[Backup]:
        found = []
        for path in self._files():
            try:
                data = json.loads(path.read_text(encoding="utf-8-sig"))
                settings = parse(data)
                at = path.stat().st_mtime
            except (OSError, ValueError, TypeError, KeyError):
                continue
            keys = sum(len(page.keys) for profile in settings.profiles for page in profile.pages)
            found.append(Backup(path.name, at, len(settings.profiles), keys))
        return found

    def read(self, name: Any) -> Settings | None:
        """The settings in one backup, or None if it isn't one of ours or won't read."""
        path = next((p for p in self._files() if p.name == name), None)
        if path is None:
            return None
        try:
            return parse(json.loads(path.read_text(encoding="utf-8-sig")))
        except (OSError, ValueError, TypeError, KeyError):
            return None


def _same(path: Path, text: str) -> bool:
    try:
        return path.read_text(encoding="utf-8-sig") == text
    except OSError:
        return False
