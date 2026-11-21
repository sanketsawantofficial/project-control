import json
from dataclasses import replace
from pathlib import Path

import pytest

from project_control.core.settings import (
    Action,
    Key,
    MicGuardSettings,
    Page,
    Profile,
    Settings,
    SettingsError,
    SettingsTooNew,
    laptop_only_changes,
    load,
    parse,
    save,
)

# The example from docs/architecture.md, "Settings file".
EXAMPLE = {
    "version": 1,
    "pages": [
        {
            "name": "Main",
            "keys": [
                {
                    "label": "Gameplay",
                    "icon": "scene",
                    "action": {"do": "scene", "name": "Gameplay"},
                },
                {"label": "Clip", "icon": "scissors", "action": {"do": "replay.save"}},
                {
                    "label": "Discord",
                    "icon": "headphones",
                    "action": {"do": "hotkey", "keys": "ctrl+shift+m"},
                },
            ],
        }
    ],
    "panic": [
        {"do": "mute", "source": "Mic"},
        {"do": "hide", "source": "Webcam"},
        {"do": "scene", "name": "BRB", "transition": "cut"},
    ],
    "micGuard": {"talkSeconds": 3, "silentMinutes": 2},
}


def problems(data) -> list[str]:
    with pytest.raises(SettingsError) as caught:
        parse(data)
    return caught.value.problems


def with_key(action: dict) -> dict:
    return {"version": 1, "pages": [{"name": "Main", "keys": [{"label": "K", "action": action}]}]}


def test_the_documented_example_reads_and_writes_back_unchanged():
    settings = parse(EXAMPLE)
    assert settings.key(0, 2).action == Action("hotkey", {"keys": "ctrl+shift+m"})
    assert [step.do for step in settings.panic] == ["mute", "hide", "scene"]
    assert settings.to_dict() == {
        "version": 2,
        "activeProfile": "Streaming",
        "welcomed": False,
        "profiles": [{"name": "Streaming", "pages": EXAMPLE["pages"]}],
        "panic": EXAMPLE["panic"],
        "micGuard": {"on": True, "talkSeconds": 3.0, "silentMinutes": 2.0, "thresholdDb": -40.0},
    }
    assert parse(settings.to_dict()) == settings  # version 2 reads back the same


def test_mic_guard_can_name_its_mic_and_level():
    data = {
        "version": 1,
        "pages": [{"name": "M"}],
        "micGuard": {"source": "Blue Yeti", "thresholdDb": -32, "on": False},
    }
    mic = parse(data).mic_guard
    assert (mic.source, mic.threshold_db, mic.on) == ("Blue Yeti", -32.0, False)
    assert parse(parse(data).to_dict()) == parse(data)


def test_missing_parts_take_defaults():
    settings = parse({"version": 1, "pages": [{"name": "Main"}]})
    assert settings.panic == ()
    assert settings.mic_guard == MicGuardSettings(3.0, 2.0)
    assert settings.pages == (Page("Main"),)


@pytest.mark.parametrize(
    "action",
    [
        {"do": "scene", "name": "Game", "uuid": "abc"},
        {"do": "mute.toggle", "source": "Mic"},
        {"do": "show.toggle", "source": "Webcam", "scene": "Game"},
        {"do": "stream.start"},
        {"do": "record.toggle"},
        {"do": "sound", "file": "C:\\Sounds\\horn.wav"},
        {"do": "media", "key": "play_pause"},
        {"do": "app", "path": "C:\\Program Files\\Spotify\\Spotify.exe"},
        {"do": "website", "url": "https://example.com"},
    ],
)
def test_every_key_type_is_accepted(action):
    assert parse(with_key(action)).key(0, 0).action.to_dict() == action


@pytest.mark.parametrize(
    ("action", "says"),
    [
        ({"do": "launch"}, "unknown action"),
        ({"name": "x"}, 'needs "do"'),
        ({"do": "scene"}, "needs 'name'"),
        ({"do": "scene", "name": ""}, "must be text"),
        ({"do": "scene", "name": 5}, "must be text"),
        ({"do": "scene", "name": "A", "transition": "fade"}, '"cut"'),
        ({"do": "media", "key": "eject"}, "play_pause"),
        ({"do": "website", "url": "javascript:alert(1)"}, "https://"),
        ({"do": "website", "url": "file:///C:/x"}, "https://"),
        ({"do": "replay.save", "seconds": 30}, "doesn't take seconds"),
        ({"do": "scene", "name": "x" * 501}, "too long"),
    ],
)
def test_a_bad_action_is_named_with_where_it_is(action, says):
    found = problems(with_key(action))
    assert len(found) == 1
    # A version 1 file becomes the "Streaming" profile, so problems point there.
    assert found[0].startswith("profiles[0].pages[0].keys[0]")
    assert says in found[0]


def test_every_problem_is_listed_not_just_the_first():
    data = {
        "version": 1,
        "pages": [{"name": "", "keys": [{"label": "A", "action": {"do": "nope"}}, "key"]}],
        "panic": [{"do": "hotkey", "keys": "f1"}],
        "micGuard": {"talkSeconds": 0, "silentMinutes": "two"},
    }
    found = problems(data)
    assert len(found) == 6
    assert any("Panic steps can be hide, mute, scene, show, unmute" in p for p in found)


@pytest.mark.parametrize("label", ["", "  ", None, "x" * 41])
def test_labels_must_be_short_text(label):
    data = with_key({"do": "stream.start"})
    data["pages"][0]["keys"][0]["label"] = label
    assert problems(data)


def test_labels_are_kept_as_plain_text():
    data = with_key({"do": "stream.start"})
    data["pages"][0]["keys"][0]["label"] = "<b>Live</b>"
    assert parse(data).key(0, 0).label == "<b>Live</b>"  # shown as text, never as HTML


@pytest.mark.parametrize("pages", [None, [], "Main", {"name": "Main"}])
def test_there_must_be_a_page(pages):
    assert problems({"version": 1, "pages": pages})


def test_page_and_key_counts_are_capped():
    keys = [{"label": "K", "action": {"do": "stream.start"}}] * 49
    assert any(
        "at most 48" in p for p in problems({"version": 1, "pages": [{"name": "M", "keys": keys}]})
    )
    pages = [{"name": "P"}] * 51
    assert any("at most 50" in p for p in problems({"version": 1, "pages": pages}))


@pytest.mark.parametrize(
    ("mic", "ok"),
    [
        ({"talkSeconds": 2, "silentMinutes": 30}, True),
        ({"talkSeconds": 1.9}, False),
        ({"talkSeconds": 11}, False),
        ({"talkSeconds": True}, False),
        ({"talkSeconds": float("nan")}, False),
        ({"silentMinutes": 0.5}, False),
        ({"thresholdDb": 3}, False),
        ({"thresholdDb": -91}, False),
        ({"source": 5}, False),
        ({"on": "yes"}, False),
        ([], False),
    ],
)
def test_mic_guard_timings_stay_sensible(mic, ok):
    data = {"version": 1, "pages": [{"name": "M"}], "micGuard": mic}
    if ok:
        parse(data)
    else:
        assert problems(data)


@pytest.mark.parametrize("version", [None, 0, "1", 1.0, True])
def test_an_unknown_version_is_refused(version):
    assert problems({"version": version, "pages": [{"name": "M"}]})


def test_a_newer_version_says_so():
    with pytest.raises(SettingsTooNew):
        parse({"version": 3, "profiles": []})


def test_a_missing_key_is_none():
    settings = parse(EXAMPLE)
    assert settings.key(0, 3) is None
    assert settings.key(1, 0) is None
    assert settings.key(-1, 0) is None


# The phone's limits

HOTKEY = Key("Discord", Action("hotkey", {"keys": "ctrl+shift+m"}))
SCENE = Key("Game", Action("scene", {"name": "Game"}))


def deck(*keys: Key) -> Settings:
    return Settings.of((Page("Main", keys),))


def test_a_phone_may_move_rename_copy_or_delete_laptop_keys():
    before = deck(SCENE, HOTKEY)
    renamed = Key("Mute Discord", HOTKEY.action)
    assert laptop_only_changes(before, deck(renamed, SCENE, renamed)) == []
    assert laptop_only_changes(before, deck(SCENE)) == []


def test_a_phone_may_not_add_or_change_what_a_laptop_key_runs():
    before = deck(SCENE, HOTKEY)
    changed = Key("Discord", Action("hotkey", {"keys": "alt+f4"}))
    app = Key("Run", Action("app", {"path": "C:\\evil.exe"}))
    site = Key("Site", Action("website", {"url": "https://example.com"}))
    assert laptop_only_changes(before, deck(changed)) == ["Discord"]
    assert laptop_only_changes(before, deck(SCENE, HOTKEY, app, site)) == ["Run", "Site"]


# The file


def test_no_file_gives_a_fresh_deck(tmp_path: Path):
    loaded = load(tmp_path / "settings.json")
    assert loaded.settings == Settings() and loaded.problem == "" and loaded.backup is None


def test_saved_settings_read_back_the_same(tmp_path: Path):
    path = tmp_path / "settings.json"
    settings = parse(EXAMPLE)
    save(path, settings)
    assert load(path).settings == settings
    assert json.loads(path.read_text(encoding="utf-8"))["version"] == 2


@pytest.mark.parametrize("text", ["{not json", '{"version": 1, "pages": []}', "\ufeff[]"])
def test_a_broken_file_is_moved_aside_never_lost(tmp_path: Path, text: str):
    path = tmp_path / "settings.json"
    path.write_text(text, encoding="utf-8")
    loaded = load(path)
    assert loaded.settings == Settings()
    assert loaded.backup is not None and loaded.backup.read_text(encoding="utf-8") == text
    assert loaded.backup.name in loaded.problem
    assert not path.exists()


def test_a_file_saved_by_notepad_with_a_byte_order_mark_reads(tmp_path: Path):
    path = tmp_path / "settings.json"
    path.write_text("\ufeff" + json.dumps(EXAMPLE), encoding="utf-8")
    assert load(path).settings == parse(EXAMPLE)


def test_two_broken_files_in_one_second_keep_both(tmp_path: Path):
    path = tmp_path / "settings.json"
    path.write_text("first", encoding="utf-8")
    first = load(path).backup
    path.write_text("second", encoding="utf-8")
    second = load(path).backup
    assert first != second
    assert first.read_text(encoding="utf-8") == "first"
    assert second.read_text(encoding="utf-8") == "second"


def test_a_file_from_a_newer_app_is_left_alone(tmp_path: Path):
    path = tmp_path / "settings.json"
    path.write_text('{"version": 7}', encoding="utf-8")
    with pytest.raises(SettingsTooNew):
        load(path)
    assert path.read_text(encoding="utf-8") == '{"version": 7}'


# Version 2: profiles


def test_a_version_1_file_converts_and_keeps_a_backup(tmp_path: Path):
    path = tmp_path / "settings.json"
    path.write_text(json.dumps(EXAMPLE), encoding="utf-8")
    loaded = load(path)
    assert [p.name for p in loaded.settings.profiles] == ["Streaming"]
    assert loaded.settings.pages[0].keys[0].label == "Gameplay"
    assert json.loads(path.read_text(encoding="utf-8"))["version"] == 2
    backups = list(tmp_path.glob("settings.v1-backup*.json"))
    assert len(backups) == 1 and json.loads(backups[0].read_text())["version"] == 1


def two_profiles(active: str = "Meetings") -> dict:
    page = {"name": "Main", "keys": [{"label": "K", "action": {"do": "stream.start"}}]}
    return {
        "version": 2,
        "activeProfile": active,
        "profiles": [{"name": "Streaming", "pages": [page]}, {"name": "Meetings", "pages": [page]}],
    }


def test_the_active_profile_is_the_one_in_use():
    settings = parse(two_profiles("Meetings"))
    assert settings.active == 1 and settings.profile.name == "Meetings"
    assert parse(two_profiles("Gone")).active == 0  # an unknown name falls back to the first


def test_profile_names_are_unique():
    data = two_profiles()
    data["profiles"][1]["name"] = "streaming"
    assert any("two profiles are called" in p for p in problems(data))


def test_with_pages_changes_only_the_profile_in_use():
    settings = parse(two_profiles("Meetings"))
    changed = settings.with_pages((Page("New"),))
    assert changed.profiles[0] == settings.profiles[0]
    assert changed.pages == (Page("New"),)


def test_a_phone_cant_sneak_a_laptop_key_into_another_profile():
    before = parse(two_profiles())
    hotkey = Key("Run", Action("hotkey", {"keys": "alt+f4"}))
    after = replace(
        before, profiles=(Profile("Streaming", (Page("Main", (hotkey,)),)), before.profiles[1])
    )
    assert laptop_only_changes(before, after) == ["Run"]


# Keys pinned to the phone's bottom bar


def test_a_deck_pins_up_to_two_keys_to_the_bottom_bar():
    from project_control.core.settings import Action, Key, Page, Profile, Settings, parse

    clip = Key("Clip", Action("replay.save"), "scissors")
    settings = Settings((Profile("Streaming", (Page("Main"),), bar=(clip,)),))
    data = settings.to_dict()
    assert data["profiles"][0]["bar"] == [
        {"label": "Clip", "icon": "scissors", "action": {"do": "replay.save"}}
    ]
    again = parse(data)
    assert again.profile.bar == (clip,)
    assert again.find("b.0") == clip and again.find("b.1") is None and again.find("b.x") is None
    assert [page.name for page in again.profile.every_page] == ["Main", "Bottom bar"]


def test_the_bottom_bar_holds_two_keys_and_no_folder():
    import pytest

    from project_control.core.settings import SettingsError, parse

    def deck(bar):
        return {
            "version": 2,
            "profiles": [{"name": "S", "pages": [{"name": "Main", "keys": []}], "bar": bar}],
        }

    three = [{"label": f"K{i}", "action": {"do": "replay.save"}} for i in range(3)]
    with pytest.raises(SettingsError, match="at most 2"):
        parse(deck(three))
    folder = [{"label": "F", "folder": [{"name": "In", "keys": []}]}]
    with pytest.raises(SettingsError, match="folder"):
        parse(deck(folder))
