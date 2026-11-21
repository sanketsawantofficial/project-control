"""Automatic deck backups: copies of the settings file, with Restore."""

import json

from project_control.core.backups import EVERY_SECONDS, KEEP, Backups
from project_control.core.settings import Settings, save


def _write(path, label):
    settings = Settings()
    first = settings.profiles[0]
    from dataclasses import replace

    settings = replace(settings, profiles=(replace(first, name=label),) + settings.profiles[1:])
    save(path, settings)


def test_a_copy_at_most_every_half_hour_and_the_last_ten(tmp_path):
    now = [1_000_000.0]
    file = tmp_path / "settings.json"
    backups = Backups(tmp_path / "backups", file, clock=lambda: now[0])
    assert backups.before_save() is None  # nothing saved yet
    _write(file, "One")
    first = backups.before_save()
    assert first is not None and first.read_text() == file.read_text()
    _write(file, "Two")
    assert backups.before_save() is None  # too soon: one copy for a run of edits
    assert backups.before_save(force=True) is not None
    assert backups.before_save(force=True) is None  # nothing changed since
    for n in range(KEEP + 3):
        _write(file, f"Deck {n}")
        backups.before_save(force=True)
    assert len(backups.list()) == KEEP
    assert backups.list()[0].decks >= 1


def test_an_old_backup_is_made_after_the_half_hour(tmp_path, monkeypatch):
    import os

    file = tmp_path / "settings.json"
    backups = Backups(tmp_path / "backups", file)
    _write(file, "One")
    made = backups.before_save()
    old = made.stat().st_mtime - EVERY_SECONDS - 5
    os.utime(made, (old, old))
    _write(file, "Two")
    assert backups.before_save() is not None


def test_a_backup_reads_back_and_strangers_are_refused(tmp_path):
    file = tmp_path / "settings.json"
    backups = Backups(tmp_path / "backups", file)
    _write(file, "Streaming plus")
    name = backups.before_save().name
    assert backups.read(name).profiles[0].name == "Streaming plus"
    assert backups.read("../settings.json") is None
    assert backups.read("nope.json") is None
    (tmp_path / "backups" / "settings broken.json").write_text("{", encoding="utf-8")
    assert [b.name for b in backups.list()] == [name]  # a broken one is skipped
    assert json.loads(file.read_text())  # the real file is untouched


async def test_restore_from_the_laptop_window_keeps_the_deck_in_use(tmp_path):
    from project_control.core.actions import FakeLaptop
    from project_control.core.hub import Hub
    from project_control.link.pairing import PairedPhones
    from project_control.web.server import Server

    file = tmp_path / "settings.json"
    _write(file, "Old deck")
    backups = Backups(tmp_path / "backups", file)
    old = backups.before_save().name
    hub = Hub(Settings(), FakeLaptop(), save=lambda s: save(file, s))
    hub.backups = backups
    _write(file, "New deck")
    server = Server(hub, PairedPhones(tmp_path / "phones.json"))
    answer = server._backup("backup_restore", old)
    assert answer["ok"] and hub.settings.profiles[0].name == "Old deck"
    labels = [backups.read(b.name).profiles[0].name for b in backups.list()]
    assert "New deck" in labels  # what was in use is a backup now
    assert not server._backup("backup_restore", "missing.json")["ok"]
