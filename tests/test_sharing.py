"""Sharing decks: saving them to a file, and adding decks from one."""

import json
from dataclasses import replace

from project_control import APP_NAME
from project_control.core.actions import FakeLaptop
from project_control.core.hub import Hub
from project_control.core.settings import (
    MAX_PROFILES,
    Action,
    Key,
    Page,
    Profile,
    Settings,
    parse,
)
from project_control.core.sharing import FORMAT, export_decks, file_name, read_decks


def two_decks() -> Settings:
    brb = Key("BRB", Action("scene", {"name": "BRB"}))
    streaming = Profile("Streaming", (Page("Main", (brb,)),))
    meetings = Profile(
        "Meetings",
        (
            Page(
                "Teams",
                (
                    Key("Mute", Action("teams.mute")),
                    Key("Horn", Action("sound", {"file": "C:/Sounds/horn.wav"})),
                    Key("Notes", Action("app", {"path": "C:/Apps/notes.exe"})),
                ),
            ),
        ),
    )
    return Settings(
        (streaming, meetings),
        panic=(Action("mute", {"source": "Mic"}),),
        welcomed=True,
    )


def test_a_saved_deck_holds_the_deck_and_nothing_of_this_laptop():
    data = export_decks(two_decks(), "Meetings")
    assert data["kind"] == "decks" and data["format"] == FORMAT and data["app"] == APP_NAME
    assert [deck["name"] for deck in data["decks"]] == ["Meetings"]
    assert "panic" not in data and "micGuard" not in data and "phones" not in json.dumps(data)
    assert [d["name"] for d in export_decks(two_decks())["decks"]] == ["Streaming", "Meetings"]


def test_file_names_are_safe_on_windows():
    assert file_name("Meetings") == "Meetings deck.json"
    assert file_name(None) == "All decks.json"
    assert file_name('a/b:c*"d"') == "a_b_c__d_ deck.json"


def test_saving_then_adding_gives_the_same_decks_under_free_names():
    settings = two_decks()
    text = json.dumps(export_decks(settings))
    incoming = read_decks(text, settings, exists=lambda path: True)
    assert incoming.ok
    assert [d.name for d in incoming.decks] == ["Streaming 2", "Meetings 2"]
    assert incoming.renamed == (("Streaming", "Streaming 2"), ("Meetings", "Meetings 2"))
    assert incoming.decks[1].pages == settings.profiles[1].pages


def test_keys_that_run_things_and_missing_files_are_named_before_adding():
    settings = two_decks()
    text = json.dumps(export_decks(settings, "Meetings"))
    incoming = read_decks(text, Settings(welcomed=True), exists=lambda path: False)
    assert incoming.ok and incoming.decks[0].name == "Meetings"
    assert incoming.runs_things == ("Notes (Meetings)",)  # Teams: mute names nothing
    assert incoming.missing_files == ("Horn (Meetings)", "Notes (Meetings)")


def test_adding_keeps_the_deck_in_use_and_never_runs_anything():
    settings = replace(two_decks(), active=1)
    laptop = FakeLaptop()
    hub = Hub(settings, laptop)
    incoming = read_decks(json.dumps(export_decks(settings, "Streaming")), settings)
    outcome = hub.add_decks(incoming)
    assert outcome.ok and outcome.text == "Added: Streaming 2"
    assert [p.name for p in hub.settings.profiles] == ["Streaming", "Meetings", "Streaming 2"]
    assert hub.settings.profile.name == "Meetings"  # the phone keeps its deck
    assert hub.settings.panic == settings.panic  # Panic stays this laptop's own
    assert laptop.calls == []


def test_an_unused_empty_deck_makes_way():
    hub = Hub(Settings(), FakeLaptop())  # a new laptop: one empty "Streaming" deck
    incoming = read_decks(json.dumps(export_decks(two_decks())), hub.settings)
    assert incoming.replaces_blank and incoming.renamed == ()
    hub.add_decks(incoming)
    assert [p.name for p in hub.settings.profiles] == ["Streaming", "Meetings"]
    assert hub.settings.welcomed and hub.settings.profile.name == "Streaming"
    assert hub.settings.profile.pages[0].keys  # the file's deck, not the empty one


def test_a_whole_settings_file_and_an_old_one_can_be_added_too():
    settings = two_decks()
    whole = read_decks(json.dumps(settings.to_dict()), Settings(welcomed=True))
    assert [d.name for d in whole.decks] == ["Streaming", "Meetings"]
    old = {"version": 1, "pages": [{"name": "Main", "keys": []}]}
    assert [d.name for d in read_decks(json.dumps(old), two_decks()).decks] == ["Streaming 2"]


def test_files_that_cant_be_used_say_why_and_add_nothing():
    settings = two_decks()
    cases = {
        "not json": "isn't JSON",
        "[]": "isn't a decks file",
        '{"hello": 1}': "no decks in it",
        json.dumps({"kind": "decks", "format": FORMAT + 1, "decks": []}): "newer version",
        json.dumps({"kind": "decks", "format": 1, "decks": []}): "at least one profile",
        json.dumps(
            {
                "kind": "decks",
                "format": 1,
                "decks": [{"name": "X", "pages": [{"name": "P", "keys": [{"label": "K"}]}]}],
            }
        ): 'needs "do"',
        "x" * 600_000: "too big",
    }
    for text, words in cases.items():
        incoming = read_decks(text, settings)
        assert not incoming.ok and words in incoming.problems[0], (text[:40], incoming.problems)
        assert not Hub(settings, FakeLaptop()).add_decks(incoming).ok


def test_never_more_decks_than_the_limit():
    many = Settings(tuple(Profile(f"Deck {i}") for i in range(MAX_PROFILES)), welcomed=True)
    incoming = read_decks(json.dumps(export_decks(two_decks(), "Meetings")), many)
    assert not incoming.ok and "the most is 20" in incoming.problems[0]


def test_long_names_stay_short_enough():
    name = "N" * 40
    settings = Settings((Profile(name), Profile("N" * 36 + " 2")), welcomed=True)
    deck = {"kind": "decks", "format": 1, "decks": [{"name": name, "pages": [{"name": "P"}]}]}
    incoming = read_decks(json.dumps(deck), settings)
    assert incoming.ok and incoming.decks[0].name == "N" * 36 + " 3"
    assert parse(replace(settings, profiles=settings.profiles + incoming.decks).to_dict())


def test_keys_pinned_to_the_bottom_bar_travel_with_the_deck():
    from project_control.core.settings import Action, Key

    settings = two_decks()
    clip = Key("Clip", Action("replay.save"), "scissors")
    profiles = (replace(settings.profiles[0], bar=(clip,)), settings.profiles[1])
    settings = replace(settings, profiles=profiles)
    text = json.dumps(export_decks(settings, "Streaming"))
    incoming = read_decks(text, settings, exists=lambda path: True)
    assert incoming.decks[0].bar == (clip,)
