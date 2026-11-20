"""Folders: a key that opens its own pages of keys, one level deep."""

import json

import pytest

from project_control.core.actions import FakeLaptop
from project_control.core.hub import Hub
from project_control.core.settings import (
    Action,
    Key,
    Page,
    Settings,
    SettingsError,
    laptop_only_changes,
    leaf_keys,
    parse,
)
from project_control.core.sharing import export_decks, read_decks

SOUNDS = {
    "label": "Sounds",
    "folder": [
        {
            "name": "Sounds",
            "keys": [
                {"label": "Horn", "action": {"do": "sound", "file": "C:/Sounds/horn.wav"}},
                {"label": "Copy", "action": {"do": "work.copy"}},
            ],
        },
        {"name": "More", "keys": [{"label": "Lock", "action": {"do": "lock"}}]},
    ],
}


def settings_with(*keys: dict) -> Settings:
    pages = [{"name": "Main", "keys": [{"label": "BRB", "action": {"do": "scene", "name": "BRB"}}]}]
    pages[0]["keys"] += list(keys)
    return parse({"version": 2, "profiles": [{"name": "Streaming", "pages": pages}]})


def test_a_folder_reads_and_writes_back_the_same():
    settings = settings_with(SOUNDS)
    folder = settings.pages[0].keys[1]
    assert folder.is_folder and folder.steps == ()
    assert [page.name for page in folder.folder] == ["Sounds", "More"]
    assert settings.to_dict()["profiles"][0]["pages"][0]["keys"][1] == SOUNDS
    assert parse(settings.to_dict()) == settings


def test_keys_are_found_by_their_place_inside_folders_too():
    settings = settings_with(SOUNDS)
    assert settings.find("0.0").label == "BRB"
    assert settings.find("0.1.0.0").label == "Horn"
    assert settings.find("0.1.1.0").label == "Lock"
    for address in ("0.1.2.0", "0.0.0.0", "0.1.0", "x.1", "0.1.0.9", "", "0..1"):
        assert settings.find(address) is None, address


@pytest.mark.parametrize(
    "key, words",
    [
        (
            {"label": "x", "folder": [{"name": "In", "keys": [SOUNDS]}]},
            "can't hold another folder",
        ),
        ({"label": "x", "folder": [], "action": {"do": "lock"}}, 'no "action" or "steps"'),
        ({"label": "x", "folder": []}, "at least one page"),
        ({"label": "x", "folder": [{"name": f"P{i}"} for i in range(11)]}, "at most 10"),
        (
            {"label": "x", "folder": [{"name": "P", "keys": [{"label": "y"}]}]},
            'needs "do"',
        ),
    ],
)
def test_folders_that_cant_work_are_refused(key, words):
    with pytest.raises(SettingsError) as error:
        settings_with(key)
    assert words in str(error.value)


def test_keys_inside_folders_count_everywhere_keys_do():
    settings = settings_with(SOUNDS)
    assert [key.label for key in leaf_keys(settings.pages)] == ["BRB", "Horn", "Copy", "Lock"]
    # A phone can't slip a key that runs a program into a folder either.
    sneaky = json.loads(json.dumps(SOUNDS))
    run = {"label": "Run", "action": {"do": "app", "path": "C:/x.exe"}}
    sneaky["folder"][1]["keys"].append(run)
    assert laptop_only_changes(settings, settings_with(sneaky)) == ["Run"]
    # And a file shared with a folder in it names what's inside.
    incoming = read_decks(json.dumps(export_decks(settings)), Settings(), exists=lambda p: False)
    assert incoming.missing_files == ("Horn (Streaming)",)
    assert incoming.summary()["decks"][0]["keys"] == 4


def test_the_phone_gets_the_folder_and_never_what_its_keys_run():
    hub = Hub(settings_with(SOUNDS), FakeLaptop())
    folder = hub.deck_message()["pages"][0]["keys"][1]
    assert folder["kind"] == "group" and folder["icon"] == "folder" and not folder["needsObs"]
    assert [page["name"] for page in folder["pages"]] == ["Sounds", "More"]
    horn = folder["pages"][0]["keys"][0]
    assert horn["label"] == "Horn" and horn["kind"] == "sound" and "file" not in horn


async def test_a_key_inside_a_folder_runs_and_the_folder_itself_doesnt():
    laptop = FakeLaptop()
    hub = Hub(settings_with(SOUNDS), laptop)
    outcome = await hub.press(hub.deck_id, "0.1.1.0")
    assert outcome.ok and laptop.calls == [("lock", "")]
    refused = await hub.press(hub.deck_id, "0.1")
    assert not refused.ok and "folder" in refused.text


def test_a_deck_with_obs_keys_only_in_a_folder_still_uses_obs():
    brb = Key("BRB", Action("scene", {"name": "BRB"}))
    folder = Key.folder_of("Scenes", (Page("Scenes", (brb,)),))
    work = Key("Copy", Action("work.copy"))
    hub = Hub(Settings.of((Page("Main", (work, folder)),)), FakeLaptop())
    assert hub.uses_obs
    hub = Hub(Settings.of((Page("Main", (work,)),)), FakeLaptop())
    assert not hub.uses_obs
