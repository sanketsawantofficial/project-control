"""Scene pictures: only while a phone asks, small and slow, taken by OBS itself."""

import asyncio

from project_control.app import EVENTS
from project_control.core.actions import FakeLaptop
from project_control.core.deckgen import build_deck
from project_control.core.hub import Hub
from project_control.core.previews import WANTED_FOR_SECONDS, Previews
from project_control.obs.client import ObsClient
from project_control.obs.fake import FakeObs


def test_the_scene_on_air_every_other_turn():
    previews = Previews(lambda: None, lambda: ["A", "B", "C"], lambda: "B", lambda m: None)
    taken = [previews.next_scene() for _ in range(8)]
    assert taken[1::2] == ["B"] * 4  # on air, every other picture
    assert {"A", "C"} <= set(taken[0::2])  # the others take their turn
    assert Previews(lambda: None, lambda: [], lambda: "", lambda m: None).next_scene() == ""


async def test_pictures_only_while_asked_for():
    now = [0.0]
    async with FakeObs() as fake:
        settings = build_deck(fake.scenes, mic="Mic/Aux", camera="Webcam", replay=True)
        hub = Hub(settings, FakeLaptop())
        sent = []
        hub.add_phone(sent.append)
        async with ObsClient(fake.host, fake.port, events=EVENTS) as client:
            await hub.attach(client)
            hub.previews.clock = lambda: now[0]
            hub.previews.every = 0.01
            assert fake.screenshots == []  # nothing until a phone asks
            answer = await hub.handle({"type": "previews", "n": 1, "on": True})
            assert answer["ok"]
            for _ in range(100):
                if len([m for m in sent if m["type"] == "preview"]) >= 3:
                    break
                await asyncio.sleep(0.01)
            pictures = [m for m in sent if m["type"] == "preview"]
            assert pictures and all(p["image"].startswith("data:image/") for p in pictures)
            assert {p["scene"] for p in pictures} <= set(hub.deck_scenes())
            now[0] += WANTED_FOR_SECONDS + 1  # no phone asked again: it stops by itself
            await asyncio.sleep(0.05)
            count = len(fake.screenshots)
            await asyncio.sleep(0.05)
            assert len(fake.screenshots) == count
            await hub.handle({"type": "previews", "n": 2, "on": False})
            await hub.previews.stop()


async def test_a_picture_obs_refuses_or_too_big_is_not_sent():
    class Refusing:
        async def call(self, *args, **kwargs):
            return {"imageData": "data:text/html;base64,PHNjcmlwdD4="}

    previews = Previews(lambda: Refusing(), lambda: ["A"], lambda: "A", lambda m: None)
    assert await previews.take("A") == ""
    assert await previews.take("") == ""
