"""The OBS client, tested against the stand-in OBS."""

import asyncio

import pytest

from project_control.obs import (
    Events,
    ObsAuthError,
    ObsClient,
    ObsClosed,
    ObsNotReachable,
    ObsRequestError,
)
from project_control.obs.client import auth_string
from project_control.obs.fake import FakeObs


@pytest.fixture
async def server():
    async with FakeObs() as fake:
        yield fake


def client_for(fake: FakeObs, **options) -> ObsClient:
    return ObsClient(fake.host, fake.port, **options)


def test_password_answer_follows_the_documented_steps():
    # Password, salt and challenge are the examples in the obs-websocket protocol document.
    answer = auth_string(
        "supersecretpassword",
        "lM1GncleQOaCu9lT1yeUZhFYnqhsLLP1G5lAGo3ixaI=",
        "+IxH4CnCiqpX1rM9scsNynZzbOe4KhDeYcTNS3PDaeY=",
    )
    assert answer == "1Ct943GAT+6YQUUX47Ia/ncufilbe6+oD6lY+5kaCu4="


async def test_connects_without_a_password(server):
    async with client_for(server) as obs:
        assert obs.connected
        assert obs.obs_version == "32.0.0"
        assert (await obs.call("GetVersion"))["rpcVersion"] == 1
    assert not obs.connected


async def test_connects_with_the_right_password():
    async with FakeObs(password="correct horse") as fake:
        async with client_for(fake, password="correct horse") as obs:
            assert obs.connected


async def test_wrong_password_is_refused():
    async with FakeObs(password="correct horse") as fake:
        with pytest.raises(ObsAuthError):
            await client_for(fake, password="wrong").connect()


async def test_missing_password_is_explained():
    async with FakeObs(password="correct horse") as fake:
        with pytest.raises(ObsAuthError, match="don't have one"):
            await client_for(fake).connect()


async def test_nothing_listening_is_reported_plainly():
    async with FakeObs() as fake:
        port = fake.port
    with pytest.raises(ObsNotReachable, match="Is OBS open"):
        await ObsClient("127.0.0.1", port, connect_timeout=2).connect()


async def test_scenes_come_back_top_to_bottom(server):
    async with client_for(server) as obs:
        scenes, live = await obs.scene_list()
    assert scenes == ["Starting soon", "Gameplay", "Just Chatting", "BRB", "Ending"]
    assert live == "Starting soon"


async def test_switching_scene_is_confirmed_by_an_event(server):
    async with client_for(server) as obs:
        waiting = asyncio.create_task(obs.wait_for_event("CurrentProgramSceneChanged"))
        await asyncio.sleep(0)
        await obs.call("SetCurrentProgramScene", {"sceneName": "Gameplay"})
        assert (await waiting)["sceneName"] == "Gameplay"
    assert server.current_scene == "Gameplay"


async def test_a_refused_request_says_why(server):
    async with client_for(server) as obs:
        with pytest.raises(ObsRequestError) as refusal:
            await obs.call("SetCurrentProgramScene", {"sceneName": "No such scene"})
    assert refusal.value.code == 600
    assert "No such scene" in str(refusal.value)


async def test_an_unknown_request_is_refused(server):
    async with client_for(server) as obs:
        with pytest.raises(ObsRequestError) as refusal:
            await obs.call("MakeCoffee")
    assert refusal.value.code == 204


async def test_no_events_unless_asked_for(server):
    async with client_for(server, events=Events.NONE) as obs:
        with pytest.raises(TimeoutError):
            waiting = obs.wait_for_event("CurrentProgramSceneChanged", timeout=0.2)
            await asyncio.gather(waiting, server.set_scene("BRB"))


async def test_meters_arrive_only_when_asked_for_by_name(server):
    server.levels["Mic/Aux"] = 0.1
    async with (
        client_for(server) as quiet,
        client_for(server, events=Events.INPUT_VOLUME_METERS) as listening,
    ):
        nothing = asyncio.create_task(quiet.wait_for_event("InputVolumeMeters", timeout=0.2))
        meters = asyncio.create_task(listening.wait_for_event("InputVolumeMeters"))
        await asyncio.sleep(0)
        await server.send_meters()
        names = [entry["inputName"] for entry in (await meters)["inputs"]]
        assert "Mic/Aux" in names
        with pytest.raises(TimeoutError):
            await nothing


async def test_a_muted_input_still_reports_its_real_level(server):
    server.levels["Mic/Aux"] = 0.25
    await server.set_muted("Mic/Aux", True)
    async with client_for(server, events=Events.INPUT_VOLUME_METERS) as obs:
        meters = asyncio.create_task(obs.wait_for_event("InputVolumeMeters"))
        await asyncio.sleep(0)
        await server.send_meters()
        mic = next(e for e in (await meters)["inputs"] if e["inputName"] == "Mic/Aux")
    assert mic["inputLevelsMul"][0] == [0.0, 0.0, 0.25]


async def test_a_batch_runs_in_order_and_reports_each_step(server):
    async with client_for(server) as obs:
        results = await obs.batch(
            [
                ("SetInputMute", {"inputName": "Mic/Aux", "inputMuted": True}),
                ("SetCurrentProgramScene", {"sceneName": "No such scene"}),
                ("SetCurrentProgramScene", {"sceneName": "BRB"}),
            ]
        )
    assert [r["requestStatus"]["result"] for r in results] == [True, False, True]
    assert server.muted["Mic/Aux"] is True
    assert server.current_scene == "BRB"


async def test_a_batch_can_stop_at_the_first_failure(server):
    async with client_for(server) as obs:
        results = await obs.batch(
            [
                ("SetCurrentProgramScene", {"sceneName": "No such scene"}),
                ("SetCurrentProgramScene", {"sceneName": "BRB"}),
            ],
            halt_on_failure=True,
        )
    assert len(results) == 1
    assert server.current_scene == "Starting soon"


async def test_a_waiting_request_fails_when_obs_goes_away():
    async with FakeObs(delay=0.5) as fake:
        obs = client_for(fake)
        await obs.connect()
        reasons = []
        obs.on_close(reasons.append)
        request = asyncio.create_task(obs.call("GetVersion"))
        await asyncio.sleep(0.05)
        await fake.drop_clients()
        with pytest.raises(ObsClosed):
            await request
        assert isinstance(await obs.wait_closed(), ObsClosed)
        assert not obs.connected
        assert len(reasons) == 1
        with pytest.raises(ObsClosed):
            await obs.call("GetVersion")
        await obs.close()
        assert len(reasons) == 1


async def test_a_slow_answer_times_out_without_breaking_the_connection():
    async with FakeObs(delay=0.3) as fake:
        async with client_for(fake) as obs:
            with pytest.raises(TimeoutError):
                await obs.call("GetVersion", timeout=0.05)
            assert (await obs.call("GetVersion", timeout=2))["rpcVersion"] == 1


async def test_a_broken_handler_does_not_stop_the_others(server):
    seen = []

    def broken(_data):
        raise RuntimeError("oops")

    async with client_for(server) as obs:
        obs.on("CurrentProgramSceneChanged", broken)
        obs.on("CurrentProgramSceneChanged", seen.append)
        await obs.call("SetCurrentProgramScene", {"sceneName": "BRB"})
        await asyncio.sleep(0.05)
    assert seen == [{"sceneName": "BRB", "sceneUuid": seen[0]["sceneUuid"]}]
