"""Decks that switch by themselves: when a program comes to the front, and while live."""

import asyncio
from dataclasses import replace

import pytest

from project_control.core.actions import FakeLaptop
from project_control.core.autoswitch import AutoSwitch, app_name
from project_control.core.hub import Hub
from project_control.core.settings import Page, Profile, Settings, SettingsError, parse


def three_decks(**live) -> Settings:
    return Settings(
        (
            Profile("Work", (Page("Main"),)),
            Profile("Meetings", (Page("Calls"),), apps=("ms-teams.exe", "zoom.exe")),
            Profile("Streaming", (Page("Scenes"),), on_live=live.get("live", True)),
        ),
        welcomed=True,
    )


def test_rules_are_kept_in_the_settings_file():
    settings = three_decks()
    data = settings.to_dict()
    rules = {"apps": ["ms-teams.exe", "zoom.exe"], "live": False}
    assert data["profiles"][1]["switchWhen"] == rules
    assert "switchWhen" not in data["profiles"][0]
    assert parse(data) == settings


BAD_RULES = [{"apps": "zoom.exe"}, {"apps": ["chrome.exe|Meet"]}, {"live": 1}]


@pytest.mark.parametrize("rules", BAD_RULES)
def test_rules_that_cant_work_are_refused(rules):
    data = three_decks().to_dict()
    data["profiles"][0]["switchWhen"] = rules
    with pytest.raises(SettingsError):
        parse(data)


def test_a_program_in_front_brings_its_deck():
    hub = Hub(three_decks(), FakeLaptop())
    said = hub.autoswitch.front_changed("Zoom.exe")
    assert said.text == "Meetings deck: Zoom is in front"
    assert hub.settings.profile.name == "Meetings"
    # Edge-triggered: picking another deck by hand sticks until the front changes.
    hub.use_profile("Work")
    assert hub.autoswitch.front_changed("zoom.exe") is None
    assert hub.settings.profile.name == "Work"
    assert hub.autoswitch.front_changed("notepad.exe") is None  # no deck for it: stays
    assert hub.autoswitch.front_changed("ms-teams.exe").ok
    assert hub.settings.profile.name == "Meetings"


class Decks:
    """Just the decks, for the switching rules alone (the real hub follows OBS too)."""

    def __init__(self, settings):
        self.settings = settings

    def use_profile(self, name):
        names = [profile.name for profile in self.settings.profiles]
        self.settings = replace(self.settings, active=names.index(name))


def test_the_live_deck_comes_and_goes_with_the_stream():
    decks = Decks(three_decks())
    switch = AutoSwitch(decks)
    decks.use_profile("Meetings")
    assert switch.live_changed(True).text == "Streaming deck: you're live"
    assert decks.settings.profile.name == "Streaming"
    assert switch.live_changed(False).text == "Meetings deck: the stream ended"
    assert decks.settings.profile.name == "Meetings"


def test_a_deck_picked_while_live_stays_after_the_stream():
    decks = Decks(three_decks())
    switch = AutoSwitch(decks)
    switch.live_changed(True)
    decks.use_profile("Work")  # chosen by hand while live
    assert switch.live_changed(False) is None
    assert decks.settings.profile.name == "Work"


def test_without_rules_nothing_switches():
    decks = Decks(three_decks(live=False))
    assert AutoSwitch(decks).live_changed(True) is None
    assert decks.settings.profile.name == "Work"


async def test_going_live_in_obs_brings_the_live_deck_and_ending_brings_it_back():
    from project_control.app import EVENTS
    from project_control.obs import ObsClient
    from project_control.obs.fake import FakeObs

    async with FakeObs() as fake:
        hub = Hub(three_decks(), FakeLaptop())
        sent = []
        hub.add_phone(sent.append)
        async with ObsClient(fake.host, fake.port, events=EVENTS) as client:
            await hub.attach(client)
            await fake.set_output("stream", True)
            await until(lambda: hub.settings.profile.name == "Streaming")
            await fake.set_output("stream", False)
            await until(lambda: hub.settings.profile.name == "Work")
    toasts = [m["text"] for m in sent if m.get("type") == "toast"]
    assert toasts == ["Streaming deck: you're live", "Work deck: the stream ended"]


async def until(check, seconds=2.0):
    loop = asyncio.get_running_loop()
    deadline = loop.time() + seconds
    while not check():
        assert loop.time() < deadline, "timed out"
        await asyncio.sleep(0.02)


def test_one_live_deck_and_rules_set_from_the_app():
    hub = Hub(three_decks(), FakeLaptop())
    outcome = hub.set_switch_rules("Work", ["Code.exe", "code.exe"], True)
    assert outcome.ok and outcome.text == "Work switches by itself"
    work, _, streaming = hub.settings.profiles
    assert work.apps == ("code.exe",) and work.on_live and not streaming.on_live
    assert not hub.set_switch_rules("Work", ["bad|name"], False).ok
    assert not hub.set_switch_rules("Gone", [], False).ok
    assert hub.set_switch_rules("Work", [], False).text == "Work switches only when you pick it"


async def test_the_laptop_watches_the_front_only_when_a_deck_asks():
    laptop = FakeLaptop(front="zoom.exe")
    hub = Hub(replace(three_decks(), profiles=three_decks().profiles[:1]), laptop)
    sent = []
    hub.add_phone(sent.append)
    watcher = asyncio.create_task(hub.watch_front_app(every=0.01))
    await asyncio.sleep(0.05)
    assert hub.settings.profile.name == "Work"  # no deck names a program: not even looked
    hub.use_settings(three_decks())
    for _ in range(100):
        if hub.settings.profile.name == "Meetings":
            break
        await asyncio.sleep(0.01)
    watcher.cancel()
    assert hub.settings.profile.name == "Meetings"
    assert {"v": 1, "type": "toast", "text": "Meetings deck: Zoom is in front"} in sent


def test_program_names_people_read():
    assert app_name("ms-teams.exe") == "Teams"
    assert app_name("resolve.exe") == "DaVinci Resolve"


# Working hours (module 26, the rest)

MON, TUE, SAT, SUN = 0, 1, 5, 6


def at(hour, minute=0):
    return hour * 60 + minute


def with_hours(hours) -> Settings:
    from project_control.core.settings import parse_hours

    settings = three_decks(live=False)
    work = replace(settings.profiles[0], hours=parse_hours(hours, "hours", []))
    profiles = (work, *settings.profiles[1:])
    return replace(settings, profiles=profiles, active=2)  # Streaming in use


def test_working_hours_are_kept_and_checked():
    from project_control.core.settings import parse_hours

    weekdays = {"days": ["mon", "tue", "wed", "thu", "fri"], "from": "09:00", "to": "17:30"}
    settings = with_hours(weekdays)
    data = settings.to_dict()
    assert data["profiles"][0]["switchWhen"]["hours"] == weekdays
    assert parse(data) == settings
    for bad in (
        {"days": [], "from": "09:00", "to": "17:00"},
        {"days": ["someday"], "from": "09:00", "to": "17:00"},
        {"days": ["mon"], "from": "9am", "to": "17:00"},
        {"days": ["mon"], "from": "09:00", "to": "09:00"},
    ):
        problems: list[str] = []
        assert parse_hours(bad, "hours", problems) is None and problems


def test_hours_cover_the_right_moments_even_past_midnight():
    from project_control.core.settings import Hours

    day = Hours((MON,), "09:00", "17:30")
    assert day.covers(MON, at(9)) and day.covers(MON, at(17, 29))
    assert not day.covers(MON, at(17, 30)) and not day.covers(TUE, at(10))
    night = Hours((SAT,), "22:00", "02:00")
    assert night.covers(SAT, at(23)) and night.covers(SUN, at(1))
    assert not night.covers(SAT, at(1)) and not night.covers(SUN, at(23))


def test_the_work_deck_comes_up_for_working_hours_and_goes_after():
    decks = Decks(with_hours({"days": ["mon"], "from": "09:00", "to": "17:00"}))
    switch = AutoSwitch(decks)
    assert switch.hours_tick(MON, at(8, 59)) is None
    assert decks.settings.profile.name == "Streaming"
    assert switch.hours_tick(MON, at(9)).text == "Work deck: working hours"
    assert decks.settings.profile.name == "Work"
    assert switch.hours_tick(MON, at(12)) is None  # edge-triggered: once
    assert switch.hours_tick(MON, at(17)).text == "Streaming deck: working hours are over"
    assert decks.settings.profile.name == "Streaming"


def test_a_deck_picked_during_hours_stays_and_live_wins():
    decks = Decks(with_hours({"days": ["mon"], "from": "09:00", "to": "17:00"}))
    switch = AutoSwitch(decks)
    switch.hours_tick(MON, at(9))
    decks.use_profile("Meetings")  # by hand
    assert switch.hours_tick(MON, at(17)) is None
    assert decks.settings.profile.name == "Meetings"
    live = Decks(with_hours({"days": ["mon"], "from": "09:00", "to": "17:00"}))
    live_switch = AutoSwitch(live)
    live_switch._live = True  # streaming: the hours don't take the phone away
    assert live_switch.hours_tick(MON, at(9)) is None
    assert live.settings.profile.name == "Streaming"


def test_hours_are_set_from_the_app():
    hub = Hub(three_decks(), FakeLaptop())
    hours = {"days": ["mon", "fri"], "from": "08:30", "to": "16:00"}
    outcome = hub.set_switch_rules("Work", [], False, hours)
    assert outcome.ok and outcome.text == "Work switches by itself"
    assert hub.settings.profiles[0].hours.to_dict() == hours
    refused = hub.set_switch_rules("Work", [], False, {"days": ["mon"], "from": "x", "to": "y"})
    assert not refused.ok and "09:00" in refused.text
    assert (
        hub.set_switch_rules("Work", [], False, None).text == "Work switches only when you pick it"
    )
