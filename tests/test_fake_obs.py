"""The stand-in OBS answers the requests the final designs need, as real OBS does
(docs/design/build-guide.md, section 13): Studio Mode and its preview, transitions, the
stream service and its numbers, sound pads, monitoring, and the mic settings window.
The app's own tests then run against it, so it must behave like OBS, not like our hopes."""

import asyncio
import re
from pathlib import Path

import pytest

from project_control.obs import Events, ObsClient, ObsRequestError
from project_control.obs.fake import FakeObs

ROOT = Path(__file__).resolve().parent.parent
EVERYTHING = (
    Events.GENERAL
    | Events.SCENES
    | Events.INPUTS
    | Events.TRANSITIONS
    | Events.OUTPUTS
    | Events.SCENE_ITEMS
    | Events.MEDIA_INPUTS
    | Events.UI
)


@pytest.fixture
async def obs():
    async with FakeObs() as fake:
        async with ObsClient(fake.host, fake.port, events=EVERYTHING) as client:
            yield fake, client


class Heard:
    """Every event of the given types, in the order OBS sent them."""

    def __init__(self, client: ObsClient, *types: str):
        self.client = client
        self.events: list[tuple[str, dict]] = []
        for kind in types:
            client.on(kind, lambda data, kind=kind: self.events.append((kind, data)))

    async def settle(self) -> list[tuple[str, dict]]:
        await quiet(self.client)
        return self.events


async def quiet(client: ObsClient) -> None:
    """Every event OBS sent so far has arrived: it answers in order on one socket, so
    the answer to one more request comes after them."""
    await client.call("GetVersion")


async def refused(client: ObsClient, request: str, data: dict | None = None) -> int:
    with pytest.raises(ObsRequestError) as refusal:
        await client.call(request, data or {})
    return refusal.value.code


def test_every_request_and_event_in_the_build_guide_is_known():
    """The build guide's list of OBS requests and the stand-in stay in step."""
    guide = (ROOT / "docs" / "design" / "build-guide.md").read_text(encoding="utf-8")
    table = guide.split("| Request or event | Why |", 1)[1].split("\n\n", 1)[0]
    names = re.findall(r"`([A-Z][A-Za-z]+)`", table)
    assert len(names) >= 20
    source = (ROOT / "project_control" / "obs" / "fake.py").read_text(encoding="utf-8")
    for name in names:
        request = hasattr(FakeObs, f"_do_{name}")
        event = f'"{name}"' in source
        assert request or event, f"the stand-in OBS doesn't know {name}"


async def test_the_stream_service_comes_with_its_key_as_obs_sends_it(obs):
    """OBS hands out the stream key with the service. The app must take it out before
    anything leaves the PC; the stand-in sends it, so tests can prove that it does."""
    fake, client = obs
    answer = await client.call("GetStreamServiceSettings")
    assert answer["streamServiceType"] == "rtmp_common"
    assert answer["streamServiceSettings"]["service"] == "Twitch"
    assert answer["streamServiceSettings"]["key"]
    fake.set_stream_service("rtmp_custom", {"server": "rtmp://example.invalid/live", "key": "k"})
    custom = await client.call("GetStreamServiceSettings")
    assert custom["streamServiceType"] == "rtmp_custom"
    assert custom["streamServiceSettings"]["server"] == "rtmp://example.invalid/live"


async def test_going_live_says_starting_first_then_live(obs):
    fake, client = obs
    heard = Heard(client, "StreamStateChanged")
    await client.call("StartStream")
    states = [(e["outputState"], e["outputActive"]) for _, e in await heard.settle()]
    assert states == [
        ("OBS_WEBSOCKET_OUTPUT_STARTING", False),
        ("OBS_WEBSOCKET_OUTPUT_STARTED", True),
    ]
    assert await refused(client, "StartStream") == 500  # already live
    await client.call("StopStream")
    states = [e["outputState"] for _, e in await heard.settle()][2:]
    assert states == ["OBS_WEBSOCKET_OUTPUT_STOPPING", "OBS_WEBSOCKET_OUTPUT_STOPPED"]
    assert await refused(client, "StopStream") == 501


async def test_going_live_can_take_a_moment_and_is_not_live_until_then(obs):
    fake, client = obs
    fake.go_live_seconds = 0.3
    heard = Heard(client, "StreamStateChanged")
    await client.call("StartStream")
    assert [e["outputState"] for _, e in await heard.settle()] == ["OBS_WEBSOCKET_OUTPUT_STARTING"]
    assert not fake.streaming
    assert await refused(client, "StartStream") == 500  # still connecting
    await client.wait_for_event("StreamStateChanged", timeout=2)
    assert fake.streaming
    assert (await client.call("GetStreamStatus"))["outputActive"] is True


async def test_stream_status_has_time_on_air_sending_speed_and_dropped_frames(obs):
    fake, client = obs
    idle = await client.call("GetStreamStatus")
    assert idle["outputActive"] is False and idle["outputBytes"] == 0
    await fake.set_output("stream", True)
    fake.dropped_frames = 12
    await asyncio.sleep(0.2)
    status = await client.call("GetStreamStatus")
    assert status["outputActive"] is True
    assert status["outputDuration"] >= 150
    assert re.fullmatch(r"\d\d:\d\d:\d\d\.\d{3}", status["outputTimecode"])
    assert status["outputBytes"] > 0
    assert status["outputSkippedFrames"] == 12
    assert status["outputTotalFrames"] >= 12
    stats = await client.call("GetStats")
    assert stats["outputSkippedFrames"] == 12
    assert {"cpuUsage", "activeFps", "availableDiskSpace"} <= set(stats)


async def test_studio_mode_turns_on_with_the_program_scene_in_the_preview(obs):
    fake, client = obs
    heard = Heard(client, "StudioModeStateChanged", "CurrentPreviewSceneChanged")
    assert await refused(client, "GetCurrentPreviewScene") == 506
    await client.call("SetStudioModeEnabled", {"studioModeEnabled": True})
    events = await heard.settle()
    assert [kind for kind, _ in events] == ["StudioModeStateChanged", "CurrentPreviewSceneChanged"]
    assert events[0][1] == {"studioModeEnabled": True}
    assert events[1][1]["sceneName"] == "Starting soon"
    preview = await client.call("GetCurrentPreviewScene")
    assert preview["sceneName"] == preview["currentPreviewSceneName"] == "Starting soon"
    listed = await client.call("GetSceneList")
    assert listed["currentPreviewSceneName"] == "Starting soon"
    await client.call("SetStudioModeEnabled", {"studioModeEnabled": True})  # no change
    assert len(await heard.settle()) == 2
    assert await refused(client, "SetStudioModeEnabled") == 300  # says neither


async def test_a_preview_scene_needs_studio_mode(obs):
    fake, client = obs
    assert await refused(client, "SetCurrentPreviewScene", {"sceneName": "BRB"}) == 506
    await fake.set_studio_mode(True)
    await quiet(client)
    heard = Heard(client, "CurrentPreviewSceneChanged")
    await client.call("SetCurrentPreviewScene", {"sceneName": "BRB"})
    assert [e["sceneName"] for _, e in await heard.settle()] == ["BRB"]
    assert fake.preview_scene == "BRB" and fake.current_scene == "Starting soon"
    assert await refused(client, "SetCurrentPreviewScene", {"sceneName": "Nope"}) == 600
    await fake.set_studio_mode(False)
    assert (await client.call("GetSceneList"))["currentPreviewSceneName"] is None


async def test_putting_the_preview_on_air_swaps_the_two_scenes(obs):
    fake, client = obs
    await fake.set_studio_mode(True)
    await fake.set_preview("Gameplay")
    await quiet(client)
    heard = Heard(client, "CurrentProgramSceneChanged", "CurrentPreviewSceneChanged")
    await client.call("TriggerStudioModeTransition")
    assert [(kind, e["sceneName"]) for kind, e in await heard.settle()] == [
        ("CurrentProgramSceneChanged", "Gameplay"),
        ("CurrentPreviewSceneChanged", "Starting soon"),
    ]
    assert fake.scene_changes[-1] == ("Gameplay", "Fade")


async def test_the_transition_changes_and_says_so(obs):
    fake, client = obs
    fake.add_transition("Swipe", "swipe_transition")
    listed = await client.call("GetSceneTransitionList")
    assert [t["transitionName"] for t in listed["transitions"]] == ["Fade", "Cut", "Swipe"]
    heard = Heard(client, "CurrentSceneTransitionChanged")
    await client.call("SetCurrentSceneTransition", {"transitionName": "Swipe"})
    assert [e["transitionName"] for _, e in await heard.settle()] == ["Swipe"]
    await client.call("SetCurrentProgramScene", {"sceneName": "BRB"})
    assert fake.scene_changes[-1] == ("BRB", "Swipe")
    code = await refused(client, "SetCurrentSceneTransition", {"transitionName": "Spin"})
    assert code == 600


async def test_a_sound_says_started_then_ended_with_its_place_in_between(obs):
    fake, client = obs
    await client.call(
        "CreateInput",
        {
            "sceneName": "Starting soon",
            "inputName": "Pad",
            "inputKind": "ffmpeg_source",
            "inputSettings": {"local_file": "C:/sounds/my-own-sound.mp3"},
        },
    )
    fake.media_lengths["Pad"] = 2500
    heard = Heard(client, "MediaInputActionTriggered", "MediaInputPlaybackStarted")
    action = "OBS_WEBSOCKET_MEDIA_INPUT_ACTION_RESTART"
    await client.call("TriggerMediaInputAction", {"inputName": "Pad", "mediaAction": action})
    assert [kind for kind, _ in await heard.settle()] == [
        "MediaInputActionTriggered",
        "MediaInputPlaybackStarted",
    ]
    playing = await client.call("GetMediaInputStatus", {"inputName": "Pad"})
    assert playing["mediaState"] == "OBS_MEDIA_STATE_PLAYING"
    assert playing["mediaDuration"] == 2500
    assert 0 <= playing["mediaCursor"] <= 2500
    ended = asyncio.ensure_future(client.wait_for_event("MediaInputPlaybackEnded", timeout=2))
    await asyncio.sleep(0)
    await fake.end_media("Pad")
    assert (await ended)["inputName"] == "Pad"
    done = await client.call("GetMediaInputStatus", {"inputName": "Pad"})
    assert done["mediaState"] == "OBS_MEDIA_STATE_ENDED"
    assert done["mediaCursor"] == done["mediaDuration"] == 2500
    stop = "OBS_WEBSOCKET_MEDIA_INPUT_ACTION_STOP"
    await client.call("TriggerMediaInputAction", {"inputName": "Pad", "mediaAction": stop})
    stopped = await client.call("GetMediaInputStatus", {"inputName": "Pad"})
    assert stopped["mediaState"] == "OBS_MEDIA_STATE_STOPPED"
    assert stopped["mediaDuration"] is None


async def test_monitoring_can_be_read_back_so_test_mode_can_put_it_back(obs):
    fake, client = obs
    first = await client.call("GetInputAudioMonitorType", {"inputName": "Mic/Aux"})
    assert first["monitorType"] == "OBS_MONITORING_TYPE_NONE"
    only = "OBS_MONITORING_TYPE_MONITOR_ONLY"
    await client.call("SetInputAudioMonitorType", {"inputName": "Mic/Aux", "monitorType": only})
    again = await client.call("GetInputAudioMonitorType", {"inputName": "Mic/Aux"})
    assert again["monitorType"] == only
    assert await refused(client, "GetInputAudioMonitorType", {"inputName": "Nope"}) == 600


async def test_the_mic_settings_window_opens_on_the_pc(obs):
    fake, client = obs
    await client.call("OpenInputPropertiesDialog", {"inputName": "Mic/Aux"})
    assert fake.opened_dialogs == ["Mic/Aux"]
    assert await refused(client, "OpenInputPropertiesDialog", {"inputName": "Nope"}) == 600


async def test_hiding_a_source_is_confirmed_by_its_own_event(obs):
    fake, client = obs
    items = await client.call("GetSceneItemList", {"sceneName": "Starting soon"})
    webcam = next(i for i in items["sceneItems"] if i["sourceName"] == "Webcam")
    heard = Heard(client, "SceneItemEnableStateChanged")
    hide = {"sceneName": "Starting soon", "sceneItemId": webcam["sceneItemId"]}
    await client.call("SetSceneItemEnabled", {**hide, "sceneItemEnabled": False})
    assert [e["sceneItemEnabled"] for _, e in await heard.settle()] == [False]
    assert not fake.visible("Starting soon", "Webcam")
