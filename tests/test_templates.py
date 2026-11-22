"""The catalogue of starting decks, and profiles: add, switch, rename, remove."""

import pytest

from project_control.core import templates
from project_control.core.actions import FakeLaptop
from project_control.core.hub import Hub
from project_control.core.settings import Page, Settings, parse
from project_control.obs import ObsClient
from project_control.obs.fake import FakeObs


def test_every_template_is_valid_and_unique():
    catalogue = templates.catalogue()
    ids = [t.id for t in catalogue]
    assert len(ids) == len(set(ids)) >= 6
    assert ids[0] == "streaming"  # the chooser shows Streaming first
    for template in catalogue:
        assert template.pages and template.description
        settings = Settings((template.profile(),))
        assert parse(settings.to_dict()) == settings  # it saves and reads back


def test_templates_are_suggested_by_running_apps():
    catalogue = templates.catalogue()
    assert templates.suggested(catalogue, {"ms-teams.exe"}) == ["meetings"]
    assert "streaming" in templates.suggested(catalogue, {"obs64.exe", "slack.exe"})


def hub_with(*names: str) -> Hub:
    from project_control.core.settings import Profile

    return Hub(Settings(tuple(Profile(n, (Page("P"),)) for n in names)), FakeLaptop())


async def test_choosing_templates_replaces_the_blank_first_deck():
    hub = Hub(Settings(), FakeLaptop())
    outcome = await hub.add_templates(["meetings", "work"])
    assert outcome.ok and "Meetings" in outcome.text
    assert [p.name for p in hub.settings.profiles] == ["Meetings", "Work"]
    assert hub.settings.welcomed and hub.settings.profile.name == "Meetings"


async def test_streaming_is_built_from_obs_when_obs_is_open():
    async with FakeObs() as fake:
        async with ObsClient(fake.host, fake.port) as obs:
            hub = Hub(Settings(), FakeLaptop())
            await hub.attach(obs)
            await hub.add_templates(["streaming"])
    labels = [key.label for key in hub.settings.pages[0].keys]
    assert "Gameplay" in labels  # the stand-in's scenes, not the template's
    assert hub.settings.panic  # and a Panic to go with them


async def test_adding_a_deck_twice_adds_it_once():
    hub = Hub(Settings(), FakeLaptop())
    await hub.add_templates(["work"])
    outcome = await hub.add_templates(["work"])
    assert outcome.text == "Nothing new to add"
    assert [p.name for p in hub.settings.profiles] == ["Work"]


def test_switch_rename_and_remove_profiles():
    hub = hub_with("Streaming", "Meetings")
    assert hub.use_profile("Meetings").ok and hub.settings.profile.name == "Meetings"
    assert not hub.use_profile("Gone").ok
    assert hub.rename_profile("Meetings", "Calls").ok
    assert not hub.rename_profile("Calls", "streaming").ok  # names stay unique
    assert hub.remove_profile("Calls").ok
    assert [p.name for p in hub.settings.profiles] == ["Streaming"]
    assert not hub.remove_profile("Streaming").ok  # keep at least one


def test_a_deck_without_obs_keys_never_mentions_obs():
    hub = hub_with("Work")
    from dataclasses import replace

    from project_control.core.settings import Action, Key

    work = replace(
        hub.settings.profiles[0], pages=(Page("P", (Key("Copy", Action("work.copy", {})),)),)
    )
    hub.use_settings(replace(hub.settings, profiles=(work,)))
    state = hub.state_message()
    assert state["usesObs"] is False and state["profile"] == "Work"
    scene = replace(work, pages=(Page("P", (Key("Go", Action("scene", {"name": "A"})),)),))
    hub.use_settings(replace(hub.settings, profiles=(scene,)))
    assert hub.state_message()["usesObs"] is True


@pytest.mark.parametrize("key_kind", ["stream.stop", "teams.leave", "zoom.leave"])
def test_keys_that_need_a_long_press_say_so(key_kind):
    from dataclasses import replace

    from project_control.core.settings import Action, Key

    hub = hub_with("D")
    profile = replace(
        hub.settings.profiles[0], pages=(Page("P", (Key("X", Action(key_kind, {})),)),)
    )
    hub.use_settings(replace(hub.settings, profiles=(profile,)))
    assert hub.deck_message()["pages"][0]["keys"][0]["hold"] is True


# Decks waiting for OBS get the person's own scenes when OBS connects


async def _obs_client(fake):
    client = ObsClient(fake.host, fake.port)
    await client.connect()
    return client


async def test_a_new_install_waits_for_what_it_will_be_used_for():
    from dataclasses import replace

    from project_control.app import fill_from_obs

    hub = Hub(Settings(), FakeLaptop())
    async with FakeObs() as fake:
        client = await _obs_client(fake)
        try:
            # Not answered yet: no streaming deck is made behind the person's back.
            assert not await fill_from_obs(hub, client, first_run=True)
            assert all(not page.keys for page in hub.settings.pages)
            hub.change_settings(replace(hub.settings, welcomed=True))  # answered "skip"
            assert await fill_from_obs(hub, client, first_run=True)
        finally:
            await client.close()
    labels = [key.label for key in hub.settings.pages[0].keys]
    assert "Gameplay" in labels and hub.settings.panic
    assert [key.label for key in hub.settings.profile.bar] == ["Clip"]


async def test_work_decks_alone_turn_obs_off_and_streaming_turns_it_on():
    hub = Hub(Settings(), FakeLaptop())
    await hub.add_templates(["work", "meetings"])
    assert hub.settings.use_obs is False and not hub.uses_obs
    await hub.add_templates(["streaming"])
    assert hub.settings.use_obs is True and hub.uses_obs
    assert (await hub.set_use_obs(False)).ok
    assert hub.settings.use_obs is False and not hub.uses_obs
    from project_control.core.settings import parse

    assert parse(hub.settings.to_dict()).use_obs is False  # kept in the settings file


async def test_a_streaming_deck_picked_without_obs_gets_the_real_scenes_later():
    from project_control.app import fill_from_obs

    hub = Hub(Settings(), FakeLaptop())
    await hub.add_templates(["meetings", "streaming"])  # OBS closed: the stand-in pages
    assert hub.settings.profiles[1].pages == templates.by_id("streaming").pages
    async with FakeObs() as fake:
        client = await _obs_client(fake)
        try:
            assert await fill_from_obs(hub, client, first_run=False)
            assert not await fill_from_obs(hub, client, first_run=False)  # only once
        finally:
            await client.close()
    streaming = hub.settings.profiles[1]
    assert "Gameplay" in [key.label for page in streaming.pages for key in page.keys]
    assert hub.settings.profiles[0].name == "Meetings"  # the others are left alone


async def test_a_changed_deck_is_never_replaced():
    from dataclasses import replace

    from project_control.app import fill_from_obs

    hub = Hub(Settings(), FakeLaptop())
    await hub.add_templates(["streaming"])
    pages = hub.settings.pages
    changed = (replace(pages[0], name="Mine"),) + pages[1:]
    hub.change_settings(hub.settings.with_pages(changed))
    async with FakeObs() as fake:
        client = await _obs_client(fake)
        try:
            assert not await fill_from_obs(hub, client, first_run=False)
        finally:
            await client.close()
    assert hub.settings.pages[0].name == "Mine"


async def test_an_empty_deck_can_be_added_again_and_again():
    hub = Hub(Settings(welcomed=True), FakeLaptop())
    await hub.add_templates(["empty"])
    await hub.add_templates(["empty", "meetings", "meetings"])
    names = [profile.name for profile in hub.settings.profiles]
    assert names == ["Streaming", "My deck", "My deck 2", "Meetings"]
    assert hub.settings.profiles[1].pages[0].keys == ()


def test_the_editing_template_uses_each_apps_own_shortcuts():
    from project_control.core.registry import REGISTRY

    editing = templates.by_id("editing")
    assert [page.name for page in editing.pages] == [
        "Resolve",
        "Premiere",
        "CapCut",
        "Photoshop",
        "Audacity",
    ]
    for page in editing.pages:
        for key in page.keys:
            kind = REGISTRY[key.action.do]
            assert kind.pack == "editing" and kind.keys and kind.focus, key.label
            assert "default shortcut" in kind.hint
    assert "resolve.exe" in editing.apps  # the deck can come up with the app


async def test_an_editing_key_brings_its_app_forward_then_presses():
    from project_control.core.actions import ActionRunner
    from project_control.core.settings import Action

    laptop = FakeLaptop()
    outcome = await ActionRunner(None, laptop).run(Action("resolve.split"))
    assert outcome.ok
    assert laptop.calls == [("focus_app", "resolve.exe"), ("hotkey", "ctrl+b")]


def test_every_editing_shortcut_is_one_the_laptop_can_press():
    from project_control.core.registry import REGISTRY
    from project_control.system.laptop import parse_keys

    editing = [kind for kind in REGISTRY.values() if kind.pack == "editing"]
    assert len(editing) >= 45  # a full set for each app, not a sample
    for kind in editing:
        parse_keys(kind.keys)  # raises if a key name is unknown
