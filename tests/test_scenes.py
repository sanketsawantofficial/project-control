"""Every OBS scene gets a key: no limit of 8, and scenes added later are offered."""

import asyncio

from project_control.core.actions import FakeLaptop
from project_control.core.deckgen import build_deck
from project_control.core.hub import Hub
from project_control.obs import ObsClient
from project_control.obs.fake import FakeObs

MIC = "Mic/Aux"


def names(page):
    return [key.label for key in page.keys]


def test_a_few_scenes_share_a_page_with_the_controls():
    scenes = [f"Scene {i}" for i in range(1, 10)]
    settings = build_deck(scenes, mic=MIC, camera="Webcam", replay=True)
    assert [page.name for page in settings.pages] == ["Main"]
    assert names(settings.pages[0]) == scenes + ["Cam"]  # Mic lives on the bottom bar
    assert [key.label for key in settings.profile.bar] == ["Clip"]


def test_every_scene_gets_a_key_however_many():
    scenes = [f"Scene {i}" for i in range(1, 15)]  # 14, as many streamers have
    settings = build_deck(scenes, mic=MIC, camera="Webcam", replay=True)
    assert [page.name for page in settings.pages] == ["Scenes", "Scenes 2", "Controls"]
    keyed = [label for page in settings.pages[:2] for label in names(page)]
    assert keyed == scenes  # all of them, in OBS's order
    assert names(settings.pages[2]) == ["Cam"]


def test_many_scenes_without_controls_need_no_controls_page():
    scenes = [f"S{i}" for i in range(11)]
    settings = build_deck(scenes, mic="", camera="", replay=False)
    assert [page.name for page in settings.pages] == ["Scenes"]


async def test_scenes_added_to_obs_later_are_offered_and_added():
    from project_control.app import EVENTS

    async with FakeObs() as fake:
        hub = Hub(build_deck(fake.scenes, mic=MIC, camera="Webcam", replay=True), FakeLaptop())
        async with ObsClient(fake.host, fake.port, events=EVENTS) as client:
            await hub.attach(client)
            assert hub.missing_scenes() == []
            await fake.add_scene("Outro")
            await fake.add_scene("Vertical cam")
            for _ in range(100):
                if len(hub.missing_scenes()) == 2:
                    break
                await asyncio.sleep(0.02)
            assert hub.missing_scenes() == ["Outro", "Vertical cam"]
            outcome = hub.add_scenes(["Outro", "Vertical cam", "Not a scene"])
            assert outcome.ok and outcome.text == "Added 2 scene keys"
            assert names(hub.settings.pages[0])[-2:] == ["Outro", "Vertical cam"]
            assert hub.missing_scenes() == []
            assert not hub.add_scenes(["Outro"]).ok


async def test_a_deck_without_obs_keys_is_never_offered_scenes():
    from project_control.core.settings import Action, Key, Page, Settings

    async with FakeObs() as fake:
        work = Settings.of((Page("Work", (Key("Copy", Action("work.copy")),)),))
        hub = Hub(work, FakeLaptop())
        async with ObsClient(fake.host, fake.port) as client:
            await hub.attach(client)
            assert hub.missing_scenes() == []
