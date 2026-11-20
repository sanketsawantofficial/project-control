import json
from pathlib import Path

import pytest

from project_control.link.pairing import PairedPhones
from project_control.utils.files import write_whole_file


def test_a_paired_phone_is_saved_and_read_back(tmp_path: Path):
    path = tmp_path / "phones.json"
    phones = PairedPhones(path)
    phone = phones.add("  Asus  ")
    assert phone.name == "Asus"
    again = PairedPhones(path)
    assert len(again) == 1
    assert again.secret_for(phone.id) == phone.secret


def test_a_blank_name_becomes_phone(tmp_path: Path):
    assert PairedPhones(tmp_path / "phones.json").add(" ").name == "Phone"


def test_removing_a_phone_locks_it_out(tmp_path: Path):
    path = tmp_path / "phones.json"
    phones = PairedPhones(path)
    phone = phones.add("Asus")
    assert phones.remove(phone.id)
    assert not phones.remove(phone.id)
    assert PairedPhones(path).secret_for(phone.id) is None


def test_each_phone_gets_its_own_secret(tmp_path: Path):
    phones = PairedPhones(tmp_path / "phones.json")
    first, second = phones.add("A"), phones.add("B")
    assert first.id != second.id and first.secret != second.secret
    assert [p.id for p in phones.all()] == [first.id, second.id]


def test_no_file_means_no_phones(tmp_path: Path):
    phones = PairedPhones(tmp_path / "nothing" / "phones.json")
    assert len(phones) == 0 and phones.secret_for("x") is None


def test_an_unknown_file_version_is_not_guessed_at(tmp_path: Path):
    path = tmp_path / "phones.json"
    path.write_text(json.dumps({"version": 99, "phones": []}), encoding="utf-8")
    with pytest.raises(ValueError, match="paired-phones file"):
        PairedPhones(path)


def test_a_whole_file_swap_leaves_no_temp_files(tmp_path: Path):
    path = tmp_path / "settings.json"
    write_whole_file(path, "one")
    write_whole_file(path, "two")
    assert path.read_text(encoding="utf-8") == "two"
    assert [p.name for p in tmp_path.iterdir()] == ["settings.json"]


def test_a_failed_write_keeps_the_old_file(tmp_path: Path, monkeypatch: pytest.MonkeyPatch):
    path = tmp_path / "settings.json"
    write_whole_file(path, "old")

    def broken_replace(*_args):
        raise OSError("disk full")

    monkeypatch.setattr("project_control.utils.files.os.replace", broken_replace)
    with pytest.raises(OSError):
        write_whole_file(path, "new")
    assert path.read_text(encoding="utf-8") == "old"
    assert [p.name for p in tmp_path.iterdir()] == ["settings.json"]
