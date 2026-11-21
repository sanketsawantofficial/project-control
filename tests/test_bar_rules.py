"""The bottom bar: shown, hidden or decided by the deck; Gaming gets the person's camera."""

from project_control.core import templates
from project_control.core.actions import FakeLaptop
from project_control.core.hub import Hub
from project_control.core.settings import Page, Profile, Settings, parse
from project_control.obs.client import ObsClient
from project_control.obs.fake import FakeObs


def test_a_deck_can_show_or_hide_its_bottom_bar():
    settings = Settings((Profile("Gaming", (Page("Play"),), show_bar=False),))
    data = settings.to_dict()
    assert data["profiles"][0]["showBar"] is False
    assert parse(data).profile.show_bar is False
    assert "showBar" not in Settings().to_dict()["profiles"][0]  # decided by the deck
    hub = Hub(settings, FakeLaptop())
    assert hub.deck_message()["showBar"] is False


def test_the_gaming_deck_hides_the_bar_and_keeps_clip_as_a_key():
    gaming = templates.by_id("gaming")
    assert gaming.show_bar is False and gaming.bar == () and gaming.camera
    assert "Clip" in [key.label for key in gaming.pages[0].keys]


async def test_gaming_gets_a_cam_key_when_obs_has_a_camera():
    from project_control.app import EVENTS

    hub = Hub(Settings(), FakeLaptop())
    async with FakeObs() as fake:
        async with ObsClient(fake.host, fake.port, events=EVENTS) as client:
            await hub.attach(client)
            await hub.add_templates(["gaming"])
    gaming = next(p for p in hub.settings.profiles if p.name == "Gaming")
    cam = [key for key in gaming.pages[0].keys if key.label == "Cam"]
    assert cam and cam[0].action.do == "show.toggle" and cam[0].action.fields["source"]
    assert gaming.show_bar is False
