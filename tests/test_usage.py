"""Learns your favourites: key counts on the laptop only, and suggestions from them."""

import json

from project_control.core.actions import FakeLaptop
from project_control.core.hub import Hub
from project_control.core.settings import Action, Key, Page, Profile, Settings
from project_control.core.usage import DAY, Usage, favourites_first, into_folder


class Clock:
    def __init__(self):
        self.now = 1_800_000_000.0

    def __call__(self):
        return self.now


def deck() -> Profile:
    keys = tuple(Key(f"K{i}", Action("work.copy" if i % 2 else "lock")) for i in range(6))
    return Profile("Work", (Page("Main", keys), Page("More", (Key("M", Action("work.paste")),))))


def test_counts_are_kept_on_the_laptop_and_survive_a_restart(tmp_path):
    clock = Clock()
    usage = Usage(tmp_path / "usage.json", clock)
    key = deck().pages[0].keys[0]
    usage.count("Work", key)
    usage.count("Work", key)  # within 30 s: not written again yet
    usage.save()
    again = Usage(tmp_path / "usage.json", clock)
    assert again.presses("Work", key) == 2
    data = json.loads((tmp_path / "usage.json").read_text())
    assert set(data) == {"version", "since", "decks"}  # counts and days, nothing else


def test_favourites_go_first_when_they_arent_already():
    usage = Usage(None, Clock())
    profile = deck()
    k = {key.label: key for page in profile.pages for key in page.keys}
    for label, times in (("M", 15), ("K5", 12), ("K0", 8), ("K3", 6), ("K2", 4)):
        for _ in range(times):
            usage.count("Work", k[label])
    best = usage.favourites(profile)
    assert [key.label for key in best] == ["M", "K5", "K0", "K3"]
    moved = favourites_first(profile, best)
    assert [key.label for key in moved.pages[0].keys] == ["M", "K5", "K0", "K3", "K1", "K2", "K4"]
    assert moved.pages[1].keys == ()
    assert usage.favourites(moved) == []  # first already: nothing to suggest


def test_one_pressed_key_is_not_enough_to_suggest():
    usage = Usage(None, Clock())
    profile = deck()
    usage.count("Work", profile.pages[1].keys[0])
    assert usage.favourites(profile) == []


def test_suggestions_are_rare_and_never_about_scene_keys():
    usage = Usage(None, Clock())
    scenes = tuple(Key(f"S{i}", Action("scene", {"name": f"S{i}"})) for i in range(3))
    profile = Profile("Stream", (Page("Main", (*scenes, Key("Clip", Action("replay.save")))),))
    for _ in range(10):
        usage.count("Stream", profile.pages[0].keys[3])
    assert usage.favourites(profile) == []  # 10 presses on the whole deck: too few
    for _ in range(40):
        usage.count("Stream", scenes[2])  # switching scenes all stream long
    assert usage.favourites(profile) == []  # Clip is the one non-scene key: alone, not enough
    usage.count("Stream", Key("Cam", Action("source.toggle", {"source": "Cam"})))
    assert usage.favourites(profile) == []  # still one key: a scene key never counts


def test_keys_unpressed_for_two_weeks_are_offered_a_folder():
    clock = Clock()
    usage = Usage(None, clock)
    profile = deck()
    assert usage.less_used(profile) == []  # too early to tell
    clock.now += 15 * DAY
    assert usage.less_used(profile) == []  # the deck wasn't used at all: nothing learned
    for key in profile.pages[0].keys[:3]:
        usage.count("Work", key)
    quiet = usage.less_used(profile)
    assert [key.label for key in quiet] == ["K3", "K4", "K5", "M"]
    tidy = into_folder(profile, quiet)
    first = tidy.pages[0].keys
    assert [key.label for key in first] == ["K0", "K1", "K2", "Less used"]
    assert [key.label for key in first[-1].folder[0].keys] == ["K3", "K4", "K5", "M"]


def test_identical_keys_are_moved_one_by_one():
    twin = Key("Same", Action("lock"))
    profile = Profile("Work", (Page("Main", (twin, Key("Same", Action("lock")))),))
    moved = favourites_first(profile, [profile.pages[0].keys[1]])
    assert len(moved.pages[0].keys) == 2  # neither copy is lost


async def test_presses_count_and_suggestions_apply_only_when_asked():
    clock = Clock()
    hub = Hub(Settings((deck(),), welcomed=True), FakeLaptop())
    hub.usage = Usage(None, clock)
    for _ in range(20):
        assert (await hub.press(hub.deck_id, "1.0")).ok  # "M" on the second page
    for _ in range(12):
        assert (await hub.press(hub.deck_id, "0.5")).ok
    assert hub.suggestions()["favourites"] == ["M", "K5"]
    assert hub.settings.pages[0].keys[0].label == "K0"  # nothing moved by itself
    outcome = hub.apply_suggestion("favourites")
    assert outcome.ok and [k.label for k in hub.settings.pages[0].keys[:2]] == ["M", "K5"]
    assert not hub.apply_suggestion("favourites").ok
    hub.usage.forget()
    assert hub.suggestions() == {"favourites": [], "lessUsed": []}
