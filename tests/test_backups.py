"""Deck backups: one automatic backup, your own ones, Restore and Delete."""

import json
import os

from project_control.core.backups import AUTO, EVERY_SECONDS, Backups
from project_control.core.settings import Settings, save


def _write(path, label):
    settings = Settings()
    first = settings.profiles[0]
    from dataclasses import replace

    settings = replace(settings, profiles=(replace(first, name=label),) + settings.profiles[1:])
    save(path, settings)


def _label(backups, name):
    return backups.read(name).profiles[0].name


def test_only_one_automatic_backup_however_much_you_change(tmp_path):
    now = [1_000_000.0]
    file = tmp_path / "settings.json"
    backups = Backups(tmp_path / "backups", file, clock=lambda: now[0])
    assert backups.before_save() is None  # nothing saved yet
    _write(file, "One")
    assert backups.before_save().name == AUTO
    _write(file, "Two")
    assert backups.before_save() is None  # too soon: it keeps your decks from before
    for n in range(12):
        _write(file, f"Deck {n}")
        backups.before_save(force=True)
    listed = backups.list()
    assert [b.automatic for b in listed] == [True]  # one, replaced each time
    assert _label(backups, AUTO) == "Deck 11"


def test_the_automatic_backup_is_replaced_after_the_half_hour(tmp_path):
    file = tmp_path / "settings.json"
    backups = Backups(tmp_path / "backups", file)
    _write(file, "One")
    made = backups.before_save()
    old = made.stat().st_mtime - EVERY_SECONDS - 5
    os.utime(made, (old, old))
    _write(file, "Two")
    assert backups.before_save() is not None and _label(backups, AUTO) == "Two"


def test_your_own_backups_stay_until_you_delete_them(tmp_path):
    file = tmp_path / "settings.json"
    backups = Backups(tmp_path / "backups", file)
    _write(file, "Mine one")
    first = backups.save_now()
    assert backups.save_now() is None  # nothing changed: no copy of a copy
    _write(file, "Mine two")
    second = backups.save_now()
    backups.before_save(force=True)
    listed = backups.list()
    assert [b.automatic for b in listed] == [True, False, False]
    assert {b.name for b in listed} == {AUTO, first.name, second.name}
    assert backups.delete(first.name) and not first.exists()
    assert not backups.delete(first.name)  # already gone
    assert not backups.delete("../settings.json") and file.exists()  # never another file
    assert backups.delete(AUTO) and [b.name for b in backups.list()] == [second.name]


def test_old_versions_ten_copies_become_one(tmp_path):
    folder = tmp_path / "backups"
    folder.mkdir()
    file = tmp_path / "settings.json"
    for n in range(10):
        _write(file, f"Old {n}")
        (folder / f"settings 2026-11-2{n % 10} 10-00-00 01.json").write_text(file.read_text())
    backups = Backups(folder, file)
    assert [b.name for b in backups.list()] == [AUTO]
    assert _label(backups, AUTO) == "Old 9"  # the newest is kept


def test_a_backup_reads_back_and_strangers_are_refused(tmp_path):
    file = tmp_path / "settings.json"
    backups = Backups(tmp_path / "backups", file)
    _write(file, "Streaming plus")
    name = backups.save_now().name
    assert _label(backups, name) == "Streaming plus"
    assert backups.read("../settings.json") is None
    assert backups.read("nope.json") is None
    (tmp_path / "backups" / "saved broken.json").write_text("{", encoding="utf-8")
    assert [b.name for b in backups.list()] == [name]  # a broken one is skipped
    assert json.loads(file.read_text())  # the real file is untouched


async def test_restore_and_delete_from_the_laptop_window(tmp_path):
    from project_control.core.actions import FakeLaptop
    from project_control.core.hub import Hub
    from project_control.link.pairing import PairedPhones
    from project_control.web.server import Server

    file = tmp_path / "settings.json"
    _write(file, "Old deck")
    backups = Backups(tmp_path / "backups", file)
    hub = Hub(Settings(), FakeLaptop(), save=lambda s: save(file, s))
    hub.backups = backups
    server = Server(hub, PairedPhones(tmp_path / "phones.json"))
    assert server._backup("backup_now", None)["text"] == "Backed up"
    old = backups.list()[0].name
    _write(file, "New deck")
    answer = server._backup("backup_restore", old)
    assert answer["ok"] and hub.settings.profiles[0].name == "Old deck"
    assert _label(backups, AUTO) == "New deck"  # what was in use: Restore can be undone
    assert not server._backup("backup_restore", "missing.json")["ok"]
    assert server._backup("backup_delete", old)["ok"]
    assert not server._backup("backup_delete", old)["ok"]
