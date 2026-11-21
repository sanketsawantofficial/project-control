"""The phone's Audio page: OBS's sound sources, their volume and mute, as OBS says."""

import asyncio

from project_control.app import EVENTS
from project_control.core.actions import FakeLaptop
from project_control.core.hub import Hub
from project_control.core.settings import Settings
from project_control.obs.client import ObsClient
from project_control.obs.fake import FakeObs


async def _until(check, tries=100):
    for _ in range(tries):
        if check():
            return True
        await asyncio.sleep(0.02)
    return False


async def test_only_sources_with_sound_and_changes_come_from_obs():
    hub = Hub(Settings(), FakeLaptop())
    sent = []
    hub.add_phone(sent.append)
    async with FakeObs() as fake:
        async with ObsClient(fake.host, fake.port, events=EVENTS) as client:
            await hub.attach(client)
            names = [s["name"] for s in hub.mixer_message()["sources"]]
            assert names == ["Desktop Audio", "Mic/Aux"]  # not the webcam
            assert [m for m in sent if m["type"] == "mixer"][-1]["sources"][0]["db"] == 0.0

            answer = await hub.handle(
                {"type": "volume", "n": 1, "name": "Desktop Audio", "db": -12}
            )
            assert answer["ok"]
            assert await _until(lambda: hub.mixer.sources["Desktop Audio"]["db"] == -12.0)
            assert fake.volumes["Desktop Audio"] == -12.0
            # never above the source's own level, never below silence
            await hub.handle({"type": "volume", "n": 2, "name": "Desktop Audio", "db": 9})
            assert await _until(lambda: fake.volumes["Desktop Audio"] == 0.0)
            assert not (await hub.handle({"type": "volume", "n": 3, "name": "Nope", "db": -1}))[
                "ok"
            ]
            assert not (await hub.handle({"type": "volume", "n": 4, "name": "Mic/Aux", "db": "x"}))[
                "ok"
            ]

            await hub.handle({"type": "mute_source", "n": 5, "name": "Mic/Aux"})
            assert await _until(lambda: hub.mixer.sources["Mic/Aux"]["muted"])
            assert any(
                m["type"] == "mixer" and m["sources"][1]["muted"] for m in sent
            )  # the phones heard it from OBS
        await _until(lambda: hub.live is None or True)
    hub.detach("OBS closed")
    assert hub.mixer_message()["sources"] == []
    assert not (await hub.set_volume("Mic/Aux", -3)).ok
