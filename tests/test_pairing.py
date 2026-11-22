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


def test_an_unknown_file_version_is_kept_aside_not_guessed_at(tmp_path: Path):
    path = tmp_path / "phones.json"
    path.write_text(json.dumps({"version": 99, "phones": []}), encoding="utf-8")
    phones = PairedPhones(path)  # the app still starts
    assert len(phones) == 0 and not path.exists()
    kept = list(tmp_path.glob("phones.broken-*.json"))
    assert len(kept) == 1 and json.loads(kept[0].read_text())["version"] == 99


def test_a_damaged_file_never_stops_the_app(tmp_path: Path):
    path = tmp_path / "phones.json"
    path.write_text("{not json", encoding="utf-8")
    assert len(PairedPhones(path)) == 0
    good = {"id": "a1", "name": "Phone", "secret": "s" * 43, "paired_at": 1}
    path.write_text(
        json.dumps(
            {"version": 1, "phones": [good, {"id": "x"}, {**good, "id": "b", "secret": ""}]}
        ),
        encoding="utf-8",
    )
    phones = PairedPhones(path)
    assert [p.id for p in phones.all()] == ["a1"]  # broken entries pair again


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


# Names: never two alike, and the phone's own name when nobody chose one


def test_two_phones_never_share_a_name(tmp_path):
    phones = PairedPhones(tmp_path / "phones.json")
    first, second, third = phones.add("Phone"), phones.add("Phone"), phones.add("phone")
    assert [first.name, second.name, third.name] == ["Phone", "Phone 2", "phone 3"]


def test_a_phone_tells_its_own_name_and_a_chosen_name_stays(tmp_path):
    phones = PairedPhones(tmp_path / "phones.json")
    default, chosen = phones.add("Phone"), phones.add("Sanket's tablet")
    assert phones.use_device_name(default.id, "ASUS_X00TD").name == "ASUS_X00TD"
    assert phones.use_device_name(chosen.id, "SM-T500") is None  # typed on the laptop: kept
    again = phones.add("Phone")
    assert phones.use_device_name(again.id, "ASUS_X00TD").name == "ASUS_X00TD 2"
    assert PairedPhones(tmp_path / "phones.json").all()[0].name == "ASUS_X00TD"  # saved


def test_renaming_on_the_laptop(tmp_path):
    phones = PairedPhones(tmp_path / "phones.json")
    a, b = phones.add("Phone"), phones.add("Phone")
    assert phones.rename(b.id, "Desk phone").name == "Desk phone"
    assert phones.rename(a.id, "Desk phone").name == "Desk phone 2"
    assert phones.rename(a.id, "   ") is None and phones.rename("nope", "x") is None


def test_the_owners_own_phone_name_replaces_the_model_given_before(tmp_path):
    phones = PairedPhones(tmp_path / "phones.json")
    first = phones.add("Phone")
    phones.use_device_name(first.id, "OnePlus CPH2447")  # a browser, or an older app
    renamed = phones.use_device_name(first.id, "Sanket's phone", "OnePlus CPH2447")
    assert renamed.name == "Sanket's phone"
    chosen = phones.add("Desk phone")
    assert phones.use_device_name(chosen.id, "Sanket's phone", "OnePlus CPH2447") is None
    assert phones.use_device_name(first.id, "Sanket's phone", "OnePlus CPH2447") is None
