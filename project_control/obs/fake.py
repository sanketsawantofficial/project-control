"""A stand-in for OBS's remote-control server.

It speaks enough of the obs-websocket v5 protocol for our tests to run on any computer,
and lets anyone try the phone page without OBS (``--fake-obs`` on the test scripts).
It shows no video and makes no sound: it only remembers scenes, mutes and levels.
"""

import asyncio
import base64
import hmac
import json
import math
import os
import uuid
from collections.abc import Awaitable, Callable
from typing import Any

from aiohttp import WSMsgType, web

from project_control.obs.client import (
    CLOSE_AUTHENTICATION_FAILED,
    CLOSE_NOT_IDENTIFIED,
    CLOSE_UNSUPPORTED_RPC_VERSION,
    OP_EVENT,
    OP_HELLO,
    OP_IDENTIFIED,
    OP_IDENTIFY,
    OP_REQUEST,
    OP_REQUEST_BATCH,
    OP_REQUEST_BATCH_RESPONSE,
    OP_REQUEST_RESPONSE,
    RPC_VERSION,
    STATUS_INVALID_RESOURCE_STATE,
    STATUS_MISSING_REQUEST_FIELD,
    STATUS_OUTPUT_NOT_RUNNING,
    STATUS_OUTPUT_RUNNING,
    STATUS_RESOURCE_ALREADY_EXISTS,
    STATUS_RESOURCE_NOT_FOUND,
    STATUS_STUDIO_MODE_NOT_ACTIVE,
    STATUS_SUCCESS,
    STATUS_UNKNOWN_REQUEST_TYPE,
    Events,
    auth_string,
)

DEFAULT_SCENES = ("Starting soon", "Gameplay", "Just Chatting", "BRB", "Ending")
DEFAULT_INPUTS = (
    ("Desktop Audio", "wasapi_output_capture"),
    ("Mic/Aux", "wasapi_input_capture"),
    ("Webcam", "dshow_input"),
)
# Kinds with no sound: OBS refuses volume requests for them, as here.
SILENT_KINDS = {
    "dshow_input",
    "image_source",
    "color_source_v3",
    "text_gdiplus_v3",
    "browser_source",
}
# What a client gets when it doesn't say which events it wants: everything but high-volume.
DEFAULT_SUBSCRIPTIONS = (1 << 11) - 1
DEFAULT_TRANSITIONS = (("Fade", "fade_transition"), ("Cut", "cut_transition"))

Result = tuple[int, str | None, dict[str, Any] | None]


def _picture(name: str, width: int = 48, height: int = 27) -> str:
    """A small PNG, a gradient in a colour made from the name, base64 encoded."""
    import struct
    import zlib

    seed = sum(name.encode()) * 37
    base = ((seed * 3) % 200 + 30, (seed * 7) % 200 + 30, (seed * 11) % 200 + 30)
    rows = b""
    for y in range(height):
        row = bytearray([0])
        for x in range(width):
            shade = 0.55 + 0.45 * (x / width) * (1 - y / (height * 1.6))
            row += bytes(min(255, int(c * shade)) for c in base)
        rows += bytes(row)

    def chunk(kind: bytes, body: bytes) -> bytes:
        crc = zlib.crc32(kind + body) & 0xFFFFFFFF
        return struct.pack(">I", len(body)) + kind + body + struct.pack(">I", crc)

    header = struct.pack(">IIBBBBB", width, height, 8, 2, 0, 0, 0)
    png = (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", header)
        + chunk(b"IDAT", zlib.compress(rows))
        + chunk(b"IEND", b"")
    )
    return base64.b64encode(png).decode()


def _id(name: str) -> str:
    return str(uuid.uuid5(uuid.NAMESPACE_URL, f"fake-obs:{name}"))


VERTICAL_VENDOR = "aitum-vertical-canvas"


class FakeObs:
    """Start with ``async with FakeObs() as obs:`` and connect an ObsClient to obs.port."""

    def __init__(
        self,
        *,
        password: str = "",
        scenes: tuple[str, ...] = DEFAULT_SCENES,
        inputs: tuple[tuple[str, str], ...] = DEFAULT_INPUTS,
        mic: str = "Mic/Aux",
        delay: float = 0.0,
        vertical: tuple[str, ...] = (),
    ):
        self.password = password
        # The Aitum Vertical plugin's canvas: its scenes, or () when the plugin isn't there.
        self.vertical_scenes = list(vertical)
        self.vertical_scene = self.vertical_scenes[0] if vertical else ""
        self.vertical_streaming = False
        self.vertical_recording = False
        self.vertical_backtrack = True
        self.vertical_clips = 0
        self.scenes = list(scenes)  # top to bottom, as the OBS window shows them
        self.screenshots: list[str] = []  # GetSourceScreenshot, by source name
        self.current_scene = self.scenes[0]
        self.inputs = dict(inputs)
        self.muted = {name: False for name in self.inputs}
        self.levels = {name: 0.0 for name in self.inputs}  # input peak, 0 to 1
        self.mic = mic
        # Every scene shows every input, numbered from 1, all visible to start with.
        self.items = {
            scene: {name: [number, True] for number, name in enumerate(self.inputs, start=1)}
            for scene in self.scenes
        }
        self.transitions = dict(DEFAULT_TRANSITIONS)  # name -> kind
        self.transition = DEFAULT_TRANSITIONS[0][0]
        self.scene_changes: list[tuple[str, str]] = []  # (scene, transition used)
        self.streaming = False
        self.stream_started: float | None = None  # loop time, for outputDuration
        self.recording = False
        self.replay_buffer = True  # on, as streamers who use clips have it
        self.replays_saved = 0
        self.volumes = {name: 0.0 for name in self.inputs}  # dB, as OBS's mixer shows
        # A few filters, as streamers have them: name -> on or off, per source
        self.filters = {name: {} for name in self.inputs}
        self.filters.setdefault(mic, {}).update({"Noise Suppression": True, "Compressor": False})
        self.studio_mode = False
        self.preview_scene = self.scenes[-1] if self.scenes else ""
        # Settings › Stream, as OBS keeps it. The key is a secret: the app must take it
        # out before anything leaves this computer (docs/design/build-guide.md, 13).
        self.stream_service = "rtmp_common"
        self.stream_settings: dict[str, Any] = {
            "service": "Twitch",
            "server": "auto",
            "key": "live_fake_stream_key_for_tests",
        }
        self.go_live_seconds = 0.0  # how long "starting" lasts before the stream is live
        self._going_live = False
        self.dropped_frames = 0  # frames the stream couldn't send
        self.bytes_per_second = 750_000  # what the stream sends (about 6 Mb/s)
        self.opened_dialogs: list[str] = []  # OpenInputPropertiesDialog, by input
        self.virtualcam = False
        self.record_paused = False
        self.chapters: list[str] = []
        self.input_settings: dict[str, dict[str, Any]] = {}  # inputs the app created
        self.monitor_types: dict[str, str] = {}
        self.media_actions: list[tuple[str, str, str]] = []  # (input, file, action)
        self.media_states: dict[str, str] = {}  # like OBS_MEDIA_STATE_PLAYING
        self.media_lengths: dict[str, int] = {}  # ms, per media input (4 s if not set)
        self.media_started: dict[str, float] = {}  # loop time each one started playing
        self.hybrid_mp4 = True  # chapters need recording as Hybrid MP4 (OBS 30.2+)
        self.delay = delay  # seconds OBS "thinks" before answering
        self.requests: list[tuple[str, dict[str, Any]]] = []
        self.host = "127.0.0.1"
        self.port = 0
        self._clients: dict[web.WebSocketResponse, int] = {}
        self._runner: web.AppRunner | None = None
        self._meters: asyncio.Task[None] | None = None
        self._later: set[asyncio.Task[None]] = set()  # things OBS finishes a moment later

    async def __aenter__(self) -> "FakeObs":
        await self.start()
        return self

    async def __aexit__(self, *_: object) -> None:
        await self.stop()

    async def start(self, host: str = "127.0.0.1", port: int = 0) -> int:
        app = web.Application()
        app.router.add_get("/", self._handle)
        self._runner = web.AppRunner(app)
        await self._runner.setup()
        site = web.TCPSite(self._runner, host, port)
        await site.start()
        self.host = host
        self.port = self._runner.addresses[0][1]
        return self.port

    async def stop(self) -> None:
        self.stop_meters()
        for task in list(self._later):
            task.cancel()
        await self.drop_clients()
        if self._runner is not None:
            await self._runner.cleanup()
            self._runner = None

    # What a person at the OBS window could do

    async def set_scene(self, name: str) -> None:
        self.current_scene = name
        self.scene_changes.append((name, self.transition))
        await self.emit(
            "CurrentProgramSceneChanged",
            {"sceneName": name, "sceneUuid": _id(name)},
            Events.SCENES,
        )

    async def set_studio_mode(self, enabled: bool) -> None:
        """Studio Mode on or off, as its button in OBS's Controls does. Turning it on puts
        the program scene in the preview too, as OBS does."""
        if self.studio_mode == enabled:
            return
        self.studio_mode = enabled
        await self.emit("StudioModeStateChanged", {"studioModeEnabled": enabled}, Events.UI)
        if enabled:
            await self.set_preview(self.current_scene)

    async def set_preview(self, name: str) -> None:
        """A scene put in the preview (Studio Mode), announced as OBS does."""
        self.preview_scene = name
        await self.emit(
            "CurrentPreviewSceneChanged",
            {"sceneName": name, "sceneUuid": _id(name)},
            Events.SCENES,
        )

    async def set_transition(self, name: str) -> None:
        """The transition scene changes use from now on."""
        self.transition = name
        await self.emit(
            "CurrentSceneTransitionChanged",
            {"transitionName": name, "transitionUuid": _id(name)},
            Events.TRANSITIONS,
        )

    def add_transition(self, name: str, kind: str) -> None:
        """A transition the streamer added in OBS (Swipe, Slide, Stinger…)."""
        self.transitions[name] = kind

    async def start_media(self, name: str) -> None:
        """A media source started playing its file, as OBS reports it."""
        self.media_states[name] = "OBS_MEDIA_STATE_PLAYING"
        self.media_started[name] = asyncio.get_running_loop().time()
        await self.emit(
            "MediaInputPlaybackStarted",
            {"inputName": name, "inputUuid": _id(name)},
            Events.MEDIA_INPUTS,
        )

    def set_stream_service(self, kind: str, settings: dict[str, Any]) -> None:
        """Settings › Stream: "rtmp_common" with a service name, or "rtmp_custom"."""
        self.stream_service = kind
        self.stream_settings = dict(settings)

    async def add_scene(self, name: str) -> None:
        """A new scene at the bottom of the list, announced as OBS does."""
        self.scenes.append(name)
        self.items[name] = {n: [i, True] for i, n in enumerate(self.inputs, start=1)}
        created = {"sceneName": name, "sceneUuid": _id(name), "isGroup": False}
        await self.emit("SceneCreated", created, Events.SCENES)
        await self.emit("SceneListChanged", {"scenes": self._scene_list()}, Events.SCENES)

    async def set_muted(self, name: str, muted: bool) -> None:
        self.muted[name] = muted
        await self.emit(
            "InputMuteStateChanged",
            {"inputName": name, "inputUuid": _id(name), "inputMuted": muted},
            Events.INPUTS,
        )

    async def set_item_enabled(self, scene: str, source: str, enabled: bool) -> None:
        item = self.items[scene][source]
        item[1] = enabled
        await self.emit(
            "SceneItemEnableStateChanged",
            {
                "sceneName": scene,
                "sceneUuid": _id(scene),
                "sceneItemId": item[0],
                "sceneItemEnabled": enabled,
            },
            Events.SCENE_ITEMS,
        )

    async def set_output(self, output: str, active: bool) -> None:
        """Start or stop "stream" or "record", and tell clients as OBS does."""
        setattr(self, "streaming" if output == "stream" else "recording", active)
        if output == "stream":
            self.stream_started = asyncio.get_running_loop().time() if active else None
        state = "OBS_WEBSOCKET_OUTPUT_STARTED" if active else "OBS_WEBSOCKET_OUTPUT_STOPPED"
        await self._output_state(output, state, active)

    async def _output_state(self, output: str, state: str, active: bool) -> None:
        event = "StreamStateChanged" if output == "stream" else "RecordStateChanged"
        await self.emit(event, {"outputActive": active, "outputState": state}, Events.OUTPUTS)

    def _soon(self, seconds: float, work: Callable[[], Awaitable[None]]) -> None:
        """Finish something a moment later, as OBS does while a stream connects."""

        async def run() -> None:
            await asyncio.sleep(seconds)
            await work()

        task = asyncio.ensure_future(run())
        self._later.add(task)
        task.add_done_callback(self._later.discard)

    async def set_replay_buffer(self, active: bool) -> None:
        self.replay_buffer = active
        state = "OBS_WEBSOCKET_OUTPUT_STARTED" if active else "OBS_WEBSOCKET_OUTPUT_STOPPED"
        await self.emit(
            "ReplayBufferStateChanged",
            {"outputActive": active, "outputState": state},
            Events.OUTPUTS,
        )

    async def rename_input(self, old: str, new: str) -> None:
        self.inputs = {new if k == old else k: v for k, v in self.inputs.items()}
        self.muted = {new if k == old else k: v for k, v in self.muted.items()}
        self.levels = {new if k == old else k: v for k, v in self.levels.items()}
        for items in self.items.values():
            if old in items:
                items[new] = items.pop(old)
        if self.mic == old:
            self.mic = new
        await self.emit(
            "InputNameChanged",
            {"inputUuid": _id(old), "oldInputName": old, "inputName": new},
            Events.INPUTS,
        )

    def visible(self, scene: str, source: str) -> bool:
        return self.items[scene][source][1]

    async def drop_clients(self) -> None:
        """Close every connection, as OBS does when it shuts down."""
        for ws in list(self._clients):
            await ws.close(code=1001, message=b"Server stopping")
        self._clients.clear()

    # Meters

    async def send_meters(self) -> None:
        """Send one level reading for every input, as OBS does 20 times a second."""
        inputs = []
        for name, peak in self.levels.items():
            volume = 0.0 if self.muted[name] else 1.0
            channel = [peak * 0.7 * volume, peak * volume, peak]
            inputs.append(
                {"inputName": name, "inputUuid": _id(name), "inputLevelsMul": [channel, channel]}
            )
        await self.emit("InputVolumeMeters", {"inputs": inputs}, Events.INPUT_VOLUME_METERS)

    def start_meters(self, period: float = 0.05) -> None:
        async def run() -> None:
            while True:
                await self.send_meters()
                await asyncio.sleep(period)

        self.stop_meters()
        self._meters = asyncio.create_task(run(), name="fake-obs-meters")

    def stop_meters(self) -> None:
        if self._meters is not None:
            self._meters.cancel()
            self._meters = None

    async def emit(self, event_type: str, data: dict[str, Any], intent: Events) -> None:
        message = json.dumps(
            {
                "op": OP_EVENT,
                "d": {"eventType": event_type, "eventIntent": int(intent), "eventData": data},
            }
        )
        for ws, subscriptions in list(self._clients.items()):
            if subscriptions & intent and not ws.closed:
                try:
                    await ws.send_str(message)
                except ConnectionError:
                    self._clients.pop(ws, None)

    # The protocol

    async def _handle(self, request: web.Request) -> web.WebSocketResponse:
        ws = web.WebSocketResponse(protocols=("obswebsocket.json",))
        await ws.prepare(request)
        hello: dict[str, Any] = {
            "obsStudioVersion": "32.0.0",
            "obsWebSocketVersion": "5.6.3",
            "rpcVersion": RPC_VERSION,
        }
        salt = challenge = ""
        if self.password:
            salt = base64.b64encode(os.urandom(32)).decode()
            challenge = base64.b64encode(os.urandom(32)).decode()
            hello["authentication"] = {"challenge": challenge, "salt": salt}
        await ws.send_json({"op": OP_HELLO, "d": hello})

        first = await ws.receive()
        payload = json.loads(first.data) if first.type is WSMsgType.TEXT else {}
        data = payload.get("d") or {}
        if payload.get("op") != OP_IDENTIFY:
            await ws.close(code=CLOSE_NOT_IDENTIFIED, message=b"Not identified")
            return ws
        if data.get("rpcVersion") != RPC_VERSION:
            await ws.close(code=CLOSE_UNSUPPORTED_RPC_VERSION, message=b"Unsupported RPC version")
            return ws
        if self.password:
            expected = auth_string(self.password, salt, challenge)
            if not hmac.compare_digest(str(data.get("authentication", "")), expected):
                await ws.close(code=CLOSE_AUTHENTICATION_FAILED, message=b"Authentication failed.")
                return ws
        self._clients[ws] = int(data.get("eventSubscriptions", DEFAULT_SUBSCRIPTIONS))
        await ws.send_json({"op": OP_IDENTIFIED, "d": {"negotiatedRpcVersion": RPC_VERSION}})

        try:
            async for message in ws:
                if message.type is WSMsgType.TEXT:
                    await self._on_message(ws, json.loads(message.data))
        finally:
            self._clients.pop(ws, None)
        return ws

    async def _on_message(self, ws: web.WebSocketResponse, payload: dict[str, Any]) -> None:
        data = payload.get("d") or {}
        if payload.get("op") == OP_REQUEST:
            answer = await self._answer(data)
            await ws.send_json(
                {"op": OP_REQUEST_RESPONSE, "d": {**answer, "requestId": data.get("requestId")}}
            )
        elif payload.get("op") == OP_REQUEST_BATCH:
            results = []
            for request in data.get("requests") or []:
                answer = await self._answer(request)
                results.append(answer)
                if data.get("haltOnFailure") and not answer["requestStatus"]["result"]:
                    break
            await ws.send_json(
                {
                    "op": OP_REQUEST_BATCH_RESPONSE,
                    "d": {"requestId": data.get("requestId"), "results": results},
                }
            )

    async def _answer(self, request: dict[str, Any]) -> dict[str, Any]:
        request_type = str(request.get("requestType", ""))
        request_data = request.get("requestData") or {}
        self.requests.append((request_type, request_data))
        if self.delay:
            await asyncio.sleep(self.delay)
        handler = getattr(self, f"_do_{request_type}", None)
        if handler is None:
            code, comment, response = STATUS_UNKNOWN_REQUEST_TYPE, "Unknown request type.", None
        else:
            code, comment, response = await handler(request_data)
        status: dict[str, Any] = {"result": code == STATUS_SUCCESS, "code": code}
        if comment:
            status["comment"] = comment
        answer: dict[str, Any] = {"requestType": request_type, "requestStatus": status}
        if response is not None:
            answer["responseData"] = response
        return answer

    # Requests (named after the real ones, so getattr finds them)

    async def _do_GetVersion(self, _: dict[str, Any]) -> Result:
        return (
            STATUS_SUCCESS,
            None,
            {
                "obsVersion": "32.0.0",
                "obsWebSocketVersion": "5.6.3",
                "rpcVersion": RPC_VERSION,
                "platform": "fake",
                "platformDescription": "Fake OBS for tests",
            },
        )

    def _scene_list(self) -> list[dict[str, Any]]:
        count = len(self.scenes)
        # Like OBS: bottom scene first, and sceneIndex counts up from the bottom.
        return [
            {"sceneIndex": count - 1 - i, "sceneName": name, "sceneUuid": _id(name)}
            for i, name in enumerate(self.scenes)
        ]

    async def _do_GetSceneList(self, _: dict[str, Any]) -> Result:
        scenes = self._scene_list()
        return (
            STATUS_SUCCESS,
            None,
            {
                "currentProgramSceneName": self.current_scene,
                "currentProgramSceneUuid": _id(self.current_scene),
                "currentPreviewSceneName": self.preview_scene if self.studio_mode else None,
                "currentPreviewSceneUuid": _id(self.preview_scene) if self.studio_mode else None,
                "scenes": list(reversed(scenes)),
            },
        )

    async def _do_GetCurrentProgramScene(self, _: dict[str, Any]) -> Result:
        scene = self.current_scene
        return STATUS_SUCCESS, None, {"sceneName": scene, "currentProgramSceneName": scene}

    async def _do_SetCurrentProgramScene(self, data: dict[str, Any]) -> Result:
        name = data.get("sceneName")
        if name is None and data.get("sceneUuid"):
            name = next((s for s in self.scenes if _id(s) == data["sceneUuid"]), "")
        if name is None:
            return (
                STATUS_MISSING_REQUEST_FIELD,
                "Your request is missing the `sceneName` field.",
                None,
            )
        if name not in self.scenes:
            comment = f"No source was found by the name of `{name}`."
            return STATUS_RESOURCE_NOT_FOUND, comment, None
        if name != self.current_scene:
            await self.set_scene(name)
        return STATUS_SUCCESS, None, None

    async def _do_GetSpecialInputs(self, _: dict[str, Any]) -> Result:
        special = dict.fromkeys(("desktop1", "desktop2", "mic1", "mic2", "mic3", "mic4"))
        if "Desktop Audio" in self.inputs:
            special["desktop1"] = "Desktop Audio"
        if self.mic in self.inputs:
            special["mic1"] = self.mic
        return STATUS_SUCCESS, None, special

    async def _do_GetInputList(self, data: dict[str, Any]) -> Result:
        kind = data.get("inputKind")
        inputs = [
            {
                "inputName": name,
                "inputUuid": _id(name),
                "inputKind": input_kind,
                "unversionedInputKind": input_kind,
            }
            for name, input_kind in self.inputs.items()
            if kind in (None, input_kind)
        ]
        return STATUS_SUCCESS, None, {"inputs": inputs}

    def _input(self, data: dict[str, Any]) -> str | None:
        name = data.get("inputName")
        if name is None and data.get("inputUuid"):
            name = next((n for n in self.inputs if _id(n) == data["inputUuid"]), None)
        return name if name in self.inputs else None

    async def _do_GetInputVolume(self, data: dict[str, Any]) -> Result:
        name = self._input(data)
        if name is None:
            return STATUS_RESOURCE_NOT_FOUND, "No source was found.", None
        if self.inputs[name] in SILENT_KINDS:
            return STATUS_INVALID_RESOURCE_STATE, "The input does not support audio.", None
        db = self.volumes[name]
        return STATUS_SUCCESS, None, {"inputVolumeDb": db, "inputVolumeMul": 10 ** (db / 20)}

    async def _do_SetInputVolume(self, data: dict[str, Any]) -> Result:
        name = self._input(data)
        if name is None:
            return STATUS_RESOURCE_NOT_FOUND, "No source was found.", None
        if "inputVolumeMul" in data:  # a multiplier: 1 is 0 dB, 0 is silence
            mul = float(data["inputVolumeMul"])
            db = -100.0 if mul <= 0 else 20 * math.log10(mul)
        else:
            db = float(data.get("inputVolumeDb", self.volumes[name]))
        self.volumes[name] = max(-100.0, min(26.0, db))  # OBS's own limits
        await self.emit(
            "InputVolumeChanged",
            {
                "inputName": name,
                "inputUuid": _id(name),
                "inputVolumeMul": 10 ** (self.volumes[name] / 20),
                "inputVolumeDb": self.volumes[name],
            },
            Events.INPUTS,
        )
        return STATUS_SUCCESS, None, None

    def _filter(self, data: dict[str, Any]) -> tuple[str | None, str | None]:
        source = data.get("sourceName")
        if source not in self.filters:
            return None, None
        name = data.get("filterName")
        return source, name if name in self.filters[source] else None

    async def _do_GetSourceFilterList(self, data: dict[str, Any]) -> Result:
        source = data.get("sourceName")
        if source not in self.filters:
            return STATUS_RESOURCE_NOT_FOUND, "No source was found.", None
        listed = [
            {"filterName": name, "filterEnabled": on, "filterIndex": i, "filterKind": "fake"}
            for i, (name, on) in enumerate(self.filters[source].items())
        ]
        return STATUS_SUCCESS, None, {"filters": listed}

    async def _do_GetSourceFilter(self, data: dict[str, Any]) -> Result:
        source, name = self._filter(data)
        if name is None:
            return STATUS_RESOURCE_NOT_FOUND, "No filter was found.", None
        return STATUS_SUCCESS, None, {"filterEnabled": self.filters[source][name]}

    async def _do_SetSourceFilterEnabled(self, data: dict[str, Any]) -> Result:
        source, name = self._filter(data)
        if name is None:
            return STATUS_RESOURCE_NOT_FOUND, "No filter was found.", None
        self.filters[source][name] = bool(data.get("filterEnabled"))
        return STATUS_SUCCESS, None, None

    async def _do_GetStudioModeEnabled(self, _: dict[str, Any]) -> Result:
        return STATUS_SUCCESS, None, {"studioModeEnabled": self.studio_mode}

    async def _do_SetStudioModeEnabled(self, data: dict[str, Any]) -> Result:
        if not isinstance(data.get("studioModeEnabled"), bool):
            return (
                STATUS_MISSING_REQUEST_FIELD,
                "Your request is missing the `studioModeEnabled` field.",
                None,
            )
        await self.set_studio_mode(data["studioModeEnabled"])
        return STATUS_SUCCESS, None, None

    async def _do_GetCurrentPreviewScene(self, _: dict[str, Any]) -> Result:
        if not self.studio_mode:
            return STATUS_STUDIO_MODE_NOT_ACTIVE, "Studio mode is not active.", None
        scene = self.preview_scene
        return (
            STATUS_SUCCESS,
            None,
            {
                "sceneName": scene,
                "sceneUuid": _id(scene),
                "currentPreviewSceneName": scene,
                "currentPreviewSceneUuid": _id(scene),
            },
        )

    async def _do_SetCurrentPreviewScene(self, data: dict[str, Any]) -> Result:
        if not self.studio_mode:
            return STATUS_STUDIO_MODE_NOT_ACTIVE, "Studio mode is not active.", None
        scene = self._scene(data)
        if scene is None:
            return STATUS_RESOURCE_NOT_FOUND, "No scene was found.", None
        await self.set_preview(scene)
        return STATUS_SUCCESS, None, None

    async def _do_TriggerStudioModeTransition(self, _: dict[str, Any]) -> Result:
        if not self.studio_mode:
            return STATUS_STUDIO_MODE_NOT_ACTIVE, "Studio mode is not active.", None
        program = self.current_scene
        await self.set_scene(self.preview_scene)
        await self.set_preview(program)  # OBS swaps them after the transition (its default)
        return STATUS_SUCCESS, None, None

    async def _do_ToggleVirtualCam(self, _: dict[str, Any]) -> Result:
        self.virtualcam = not self.virtualcam
        return STATUS_SUCCESS, None, {"outputActive": self.virtualcam}

    async def _do_ToggleRecordPause(self, _: dict[str, Any]) -> Result:
        if not self.recording:
            return STATUS_OUTPUT_NOT_RUNNING, "The record output is not running.", None
        self.record_paused = not self.record_paused
        return STATUS_SUCCESS, None, None

    async def _do_CreateRecordChapter(self, data: dict[str, Any]) -> Result:
        if not self.recording:
            return STATUS_OUTPUT_NOT_RUNNING, "The record output is not running.", None
        if not self.hybrid_mp4:
            return STATUS_INVALID_RESOURCE_STATE, "The output does not support chapters.", None
        self.chapters.append(str(data.get("chapterName") or f"Chapter {len(self.chapters) + 1}"))
        return STATUS_SUCCESS, None, None

    async def _do_GetInputMute(self, data: dict[str, Any]) -> Result:
        name = self._input(data)
        if name is None:
            return STATUS_RESOURCE_NOT_FOUND, "No source was found.", None
        return STATUS_SUCCESS, None, {"inputMuted": self.muted[name]}

    async def _do_SetInputMute(self, data: dict[str, Any]) -> Result:
        name = self._input(data)
        if name is None:
            return STATUS_RESOURCE_NOT_FOUND, "No source was found.", None
        if "inputMuted" not in data:
            return (
                STATUS_MISSING_REQUEST_FIELD,
                "Your request is missing the `inputMuted` field.",
                None,
            )
        if self.muted[name] != bool(data["inputMuted"]):
            await self.set_muted(name, bool(data["inputMuted"]))
        return STATUS_SUCCESS, None, None

    async def _do_ToggleInputMute(self, data: dict[str, Any]) -> Result:
        name = self._input(data)
        if name is None:
            return STATUS_RESOURCE_NOT_FOUND, "No source was found.", None
        await self.set_muted(name, not self.muted[name])
        return STATUS_SUCCESS, None, {"inputMuted": self.muted[name]}

    async def _do_GetStats(self, _: dict[str, Any]) -> Result:
        return (
            STATUS_SUCCESS,
            None,
            {
                "cpuUsage": 3.2,
                "memoryUsage": 412.0,
                "availableDiskSpace": 51200.0,
                "activeFps": 30.0,
                "averageFrameRenderTime": 2.1,
                "renderSkippedFrames": 0,
                "renderTotalFrames": 1000,
                "outputSkippedFrames": self.dropped_frames,
                "outputTotalFrames": max(1000, self.dropped_frames),
            },
        )

    def _scene(self, data: dict[str, Any]) -> str | None:
        name = data.get("sceneName")
        if name is None and data.get("sceneUuid"):
            name = next((s for s in self.scenes if _id(s) == data["sceneUuid"]), None)
        return name if name in self.scenes else None

    async def _do_GetSceneItemList(self, data: dict[str, Any]) -> Result:
        scene = self._scene(data)
        if scene is None:
            return STATUS_RESOURCE_NOT_FOUND, "No scene was found.", None
        items = [
            {
                "sceneItemId": number,
                "sourceName": source,
                "sourceUuid": _id(source),
                "sceneItemEnabled": enabled,
                "sceneItemIndex": index,
            }
            for index, (source, (number, enabled)) in enumerate(self.items[scene].items())
        ]
        return STATUS_SUCCESS, None, {"sceneItems": items}

    async def _do_GetSceneItemEnabled(self, data: dict[str, Any]) -> Result:
        scene = self._scene(data)
        source = self._item_source(scene, data.get("sceneItemId"))
        if scene is None or source is None:
            return STATUS_RESOURCE_NOT_FOUND, "No scene item was found.", None
        return STATUS_SUCCESS, None, {"sceneItemEnabled": self.visible(scene, source)}

    async def _do_SetSceneItemEnabled(self, data: dict[str, Any]) -> Result:
        scene = self._scene(data)
        source = self._item_source(scene, data.get("sceneItemId"))
        if scene is None or source is None:
            return STATUS_RESOURCE_NOT_FOUND, "No scene item was found.", None
        if "sceneItemEnabled" not in data:
            return (
                STATUS_MISSING_REQUEST_FIELD,
                "Your request is missing the `sceneItemEnabled` field.",
                None,
            )
        enabled = bool(data["sceneItemEnabled"])
        if self.visible(scene, source) != enabled:
            await self.set_item_enabled(scene, source, enabled)
        return STATUS_SUCCESS, None, None

    def _item_source(self, scene: str | None, number: Any) -> str | None:
        if scene is None:
            return None
        return next((s for s, (n, _) in self.items[scene].items() if n == number), None)

    async def _do_GetSceneTransitionList(self, _: dict[str, Any]) -> Result:
        transitions = [
            {"transitionName": name, "transitionUuid": _id(name), "transitionKind": kind}
            for name, kind in self.transitions.items()
        ]
        return (
            STATUS_SUCCESS,
            None,
            {
                "currentSceneTransitionName": self.transition,
                "currentSceneTransitionUuid": _id(self.transition),
                "currentSceneTransitionKind": self.transitions[self.transition],
                "transitions": transitions,
            },
        )

    async def _do_SetCurrentSceneTransition(self, data: dict[str, Any]) -> Result:
        name = data.get("transitionName")
        if name not in self.transitions:
            return STATUS_RESOURCE_NOT_FOUND, "No transition was found.", None
        await self.set_transition(name)
        return STATUS_SUCCESS, None, None

    async def _do_GetStreamServiceSettings(self, _: dict[str, Any]) -> Result:
        return (
            STATUS_SUCCESS,
            None,
            {
                "streamServiceType": self.stream_service,
                "streamServiceSettings": dict(self.stream_settings),
            },
        )

    def _frames(self, duration_ms: int) -> int:
        return max(self.dropped_frames, duration_ms * 30 // 1000)  # 30 frames a second

    async def _do_GetStreamStatus(self, _: dict[str, Any]) -> Result:
        duration = 0
        if self.stream_started is not None:
            duration = int((asyncio.get_running_loop().time() - self.stream_started) * 1000)
        hours, rest = divmod(duration, 3_600_000)
        minutes, rest = divmod(rest, 60_000)
        seconds, millis = divmod(rest, 1000)
        return (
            STATUS_SUCCESS,
            None,
            {
                "outputActive": self.streaming,
                "outputReconnecting": False,
                "outputTimecode": f"{hours:02}:{minutes:02}:{seconds:02}.{millis:03}",
                "outputDuration": duration,
                "outputCongestion": 0.0,
                "outputBytes": duration * self.bytes_per_second // 1000,
                "outputSkippedFrames": self.dropped_frames if self.streaming else 0,
                "outputTotalFrames": self._frames(duration) if self.streaming else 0,
            },
        )

    async def _do_StartStream(self, _: dict[str, Any]) -> Result:
        if self.streaming or self._going_live:
            return STATUS_OUTPUT_RUNNING, "The stream output is already running.", None
        # Like OBS: "starting" at once, live once the service answers.
        self._going_live = True
        await self._output_state("stream", "OBS_WEBSOCKET_OUTPUT_STARTING", False)

        async def live() -> None:
            self._going_live = False
            await self.set_output("stream", True)

        if self.go_live_seconds:
            self._soon(self.go_live_seconds, live)
        else:
            await live()
        return STATUS_SUCCESS, None, None

    async def _do_StopStream(self, _: dict[str, Any]) -> Result:
        if not self.streaming:
            return STATUS_OUTPUT_NOT_RUNNING, "The stream output is not running.", None
        await self._output_state("stream", "OBS_WEBSOCKET_OUTPUT_STOPPING", True)
        await self.set_output("stream", False)
        return STATUS_SUCCESS, None, None

    async def _do_GetRecordStatus(self, _: dict[str, Any]) -> Result:
        return (
            STATUS_SUCCESS,
            None,
            {"outputActive": self.recording, "outputPaused": self.record_paused},
        )

    async def _do_StartRecord(self, _: dict[str, Any]) -> Result:
        if self.recording:
            return STATUS_OUTPUT_RUNNING, "The record output is already running.", None
        await self.set_output("record", True)
        return STATUS_SUCCESS, None, None

    async def _do_StopRecord(self, _: dict[str, Any]) -> Result:
        if not self.recording:
            return STATUS_OUTPUT_NOT_RUNNING, "The record output is not running.", None
        await self.set_output("record", False)
        return STATUS_SUCCESS, None, {"outputPath": "C:/Videos/fake.mkv"}

    async def _do_GetReplayBufferStatus(self, _: dict[str, Any]) -> Result:
        return STATUS_SUCCESS, None, {"outputActive": self.replay_buffer}

    async def _do_StartReplayBuffer(self, _: dict[str, Any]) -> Result:
        if self.replay_buffer:
            return STATUS_OUTPUT_RUNNING, "The replay buffer output is already running.", None
        await self.set_replay_buffer(True)
        return STATUS_SUCCESS, None, None

    # The Aitum Vertical plugin (vendor "aitum-vertical-canvas"), as its source answers:
    # every answer carries "success"; events come as VendorEvent with width and height.

    async def _do_CallVendorRequest(self, data: dict[str, Any]) -> Result:
        if data.get("vendorName") != VERTICAL_VENDOR or not self.vertical_scenes:
            return STATUS_RESOURCE_NOT_FOUND, "No vendor was found by that name.", None
        kind = data.get("requestType")
        asked = data.get("requestData") or {}
        handler = getattr(self, f"_vertical_{kind}", None)
        if handler is None:
            return STATUS_RESOURCE_NOT_FOUND, "No request was found by that name.", None
        answer = await handler(asked)
        return (
            STATUS_SUCCESS,
            None,
            {"vendorName": VERTICAL_VENDOR, "requestType": kind, "responseData": answer},
        )

    async def vertical_event(self, kind: str, extra: dict[str, Any] | None = None) -> None:
        body = {**(extra or {}), "width": 1080, "height": 1920}
        await self.emit(
            "VendorEvent",
            {"vendorName": VERTICAL_VENDOR, "eventType": kind, "eventData": body},
            Events.VENDORS,
        )

    async def _vertical_version(self, _: dict[str, Any]) -> dict[str, Any]:
        return {"version": "1.6.8", "success": True}

    async def _vertical_get_scenes(self, _: dict[str, Any]) -> dict[str, Any]:
        return {"scenes": [{"name": name} for name in self.vertical_scenes], "success": True}

    async def _vertical_current_scene(self, _: dict[str, Any]) -> dict[str, Any]:
        return {"scene": self.vertical_scene, "success": True}

    async def _vertical_switch_scene(self, asked: dict[str, Any]) -> dict[str, Any]:
        name = asked.get("scene") or ""
        if not name:
            return {"error": "'scene' not set", "success": False}
        if name in self.vertical_scenes and name != self.vertical_scene:  # unknown: nothing
            old, self.vertical_scene = self.vertical_scene, name
            await self.vertical_event("switch_scene", {"old_scene": old, "new_scene": name})
        return {"success": True}  # whatever happened, as the plugin answers

    async def _vertical_status(self, _: dict[str, Any]) -> dict[str, Any]:
        return {
            "streaming": self.vertical_streaming,
            "recording": self.vertical_recording,
            "backtrack": self.vertical_backtrack,
            "virtual_camera": False,
            "success": True,
        }

    async def _vertical_start_streaming(self, _: dict[str, Any]) -> dict[str, Any]:
        if not self.vertical_streaming:
            self.vertical_streaming = True
            await self.vertical_event("streaming_starting")
            await self.vertical_event("streaming_started")
        return {"success": True}

    async def _vertical_stop_streaming(self, _: dict[str, Any]) -> dict[str, Any]:
        if self.vertical_streaming:
            self.vertical_streaming = False
            await self.vertical_event("streaming_stopping")
            await self.vertical_event("streaming_stopped", {"code": 0, "last_error": ""})
        return {"success": True}

    async def _vertical_toggle_recording(self, _: dict[str, Any]) -> dict[str, Any]:
        self.vertical_recording = not self.vertical_recording
        if self.vertical_recording:
            await self.vertical_event("recording_started")
        else:
            await self.vertical_event("recording_stopped", {"code": 0, "last_error": ""})
        return {"success": True}

    async def _vertical_save_backtrack(self, _: dict[str, Any]) -> dict[str, Any]:
        if self.vertical_backtrack:
            await self.vertical_event("backtrack_saving")
            self.vertical_clips += 1
            await self.vertical_event("backtrack_saved")
        return {"success": True}

    # Sounds: a media source the app makes, plays and restarts (obs-websocket v5 names)

    async def _do_CreateInput(self, data: dict[str, Any]) -> Result:
        scene, name = self._scene(data), data.get("inputName")
        if scene is None:
            return STATUS_RESOURCE_NOT_FOUND, "No scene was found.", None
        if not isinstance(name, str) or not name or name in self.inputs:
            return STATUS_RESOURCE_ALREADY_EXISTS, "A source by that name already exists.", None
        self.inputs[name] = str(data.get("inputKind", ""))
        self.muted[name] = False
        self.levels[name] = 0.0
        self.volumes[name] = 0.0
        self.filters[name] = {}
        self.input_settings[name] = dict(data.get("inputSettings") or {})
        number = 1 + max((n for items in self.items.values() for n, _ in items.values()), default=0)
        self.items[scene][name] = [number, bool(data.get("sceneItemEnabled", True))]
        return STATUS_SUCCESS, None, {"inputUuid": _id(name), "sceneItemId": number}

    async def _do_GetSourceScreenshot(self, data: dict[str, Any]) -> Result:
        """A small picture of a scene: a colour of its own, as a PNG (real OBS sends the
        format asked for)."""
        name = data.get("sourceName")
        if name not in self.scenes and name not in self.inputs:
            return STATUS_RESOURCE_NOT_FOUND, "No source was found.", None
        self.screenshots.append(name)
        image = _picture(str(name))
        return STATUS_SUCCESS, None, {"imageData": "data:image/png;base64," + image}

    async def _do_GetSceneItemId(self, data: dict[str, Any]) -> Result:
        scene = self._scene(data)
        source = data.get("sourceName")
        if scene is None or source not in self.items[scene]:
            return STATUS_RESOURCE_NOT_FOUND, "No scene item was found.", None
        return STATUS_SUCCESS, None, {"sceneItemId": self.items[scene][source][0]}

    async def _do_CreateSceneItem(self, data: dict[str, Any]) -> Result:
        scene = self._scene(data)
        source = data.get("sourceName")
        if scene is None or source not in self.inputs:
            return STATUS_RESOURCE_NOT_FOUND, "No source was found.", None
        number = 1 + max((n for items in self.items.values() for n, _ in items.values()), default=0)
        self.items[scene][source] = [number, bool(data.get("sceneItemEnabled", True))]
        return STATUS_SUCCESS, None, {"sceneItemId": number}

    async def _do_SetInputSettings(self, data: dict[str, Any]) -> Result:
        name = self._input(data)
        if name is None:
            return STATUS_RESOURCE_NOT_FOUND, "No source was found.", None
        settings = self.input_settings.setdefault(name, {})
        if data.get("overlay", True):
            settings.update(data.get("inputSettings") or {})
        else:
            self.input_settings[name] = dict(data.get("inputSettings") or {})
        return STATUS_SUCCESS, None, None

    async def _do_SetInputAudioMonitorType(self, data: dict[str, Any]) -> Result:
        name = self._input(data)
        if name is None:
            return STATUS_RESOURCE_NOT_FOUND, "No source was found.", None
        self.monitor_types[name] = str(data.get("monitorType", ""))
        return STATUS_SUCCESS, None, None

    async def _do_GetInputAudioMonitorType(self, data: dict[str, Any]) -> Result:
        name = self._input(data)
        if name is None:
            return STATUS_RESOURCE_NOT_FOUND, "No source was found.", None
        kind = self.monitor_types.get(name, "OBS_MONITORING_TYPE_NONE")
        return STATUS_SUCCESS, None, {"monitorType": kind}

    async def _do_OpenInputPropertiesDialog(self, data: dict[str, Any]) -> Result:
        """Opens the source's settings window on the PC (the silent mic alert's button)."""
        name = self._input(data)
        if name is None:
            return STATUS_RESOURCE_NOT_FOUND, "No source was found.", None
        self.opened_dialogs.append(name)
        return STATUS_SUCCESS, None, None

    async def _do_TriggerMediaInputAction(self, data: dict[str, Any]) -> Result:
        name = self._input(data)
        if name is None:
            return STATUS_RESOURCE_NOT_FOUND, "No source was found.", None
        file = str(self.input_settings.get(name, {}).get("local_file", ""))
        action = str(data.get("mediaAction", ""))
        self.media_actions.append((name, file, action))
        await self.emit(
            "MediaInputActionTriggered",
            {"inputName": name, "inputUuid": _id(name), "mediaAction": action},
            Events.MEDIA_INPUTS,
        )
        if action.endswith("RESTART") or action.endswith("PLAY"):
            await self.start_media(name)
        elif action.endswith("STOP"):
            self.media_states[name] = "OBS_MEDIA_STATE_STOPPED"
        return STATUS_SUCCESS, None, None

    async def _do_GetMediaInputStatus(self, data: dict[str, Any]) -> Result:
        name = self._input(data)
        if name is None:
            return STATUS_RESOURCE_NOT_FOUND, "No source was found.", None
        state = self.media_states.get(name, "OBS_MEDIA_STATE_NONE")
        duration = cursor = None
        if state in ("OBS_MEDIA_STATE_PLAYING", "OBS_MEDIA_STATE_ENDED"):
            duration = self.media_lengths.get(name, 4000)
            started = self.media_started.get(name, asyncio.get_running_loop().time())
            played = int((asyncio.get_running_loop().time() - started) * 1000)
            cursor = duration if state == "OBS_MEDIA_STATE_ENDED" else min(duration, played)
        return (
            STATUS_SUCCESS,
            None,
            {"mediaState": state, "mediaDuration": duration, "mediaCursor": cursor},
        )

    async def end_media(self, name: str) -> None:
        """A media source reached the end of its file, as OBS reports it."""
        self.media_states[name] = "OBS_MEDIA_STATE_ENDED"
        await self.emit(
            "MediaInputPlaybackEnded",
            {"inputName": name, "inputUuid": _id(name)},
            Events.MEDIA_INPUTS,
        )

    async def _do_SaveReplayBuffer(self, _: dict[str, Any]) -> Result:
        if not self.replay_buffer:
            return STATUS_OUTPUT_NOT_RUNNING, "The replay buffer output is not running.", None
        self.replays_saved += 1
        return STATUS_SUCCESS, None, None
