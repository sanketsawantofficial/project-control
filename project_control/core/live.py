"""What is true in OBS right now, and Mic Guard watching the mic.

Everything here comes from OBS's own answers and events, never from what we asked for
("never guess"). The app sends the phone a full `state` when it connects and again only
when something changes, and an `alert` when Mic Guard has something to say.
"""

import asyncio
import logging
import math
import time
from collections.abc import Callable
from typing import Any

from project_control.core.levels import fader_percent
from project_control.core.micguard import MicGuard, TalkDetector, input_peak_db
from project_control.core.settings import MicGuardSettings
from project_control.core.vertical import Vertical
from project_control.link.protocol import VERSION
from project_control.obs.client import ObsClient, ObsRequestError

log = logging.getLogger(__name__)

STARTED = "OBS_WEBSOCKET_OUTPUT_STARTED"
STOPPED = "OBS_WEBSOCKET_OUTPUT_STOPPED"
STREAM_WORDS = {
    "OBS_WEBSOCKET_OUTPUT_STARTING": "starting",
    STARTED: "live",
    "OBS_WEBSOCKET_OUTPUT_RECONNECTING": "reconnecting",
    "OBS_WEBSOCKET_OUTPUT_RECONNECTED": "live",
    "OBS_WEBSOCKET_OUTPUT_STOPPING": "stopping",
    STOPPED: "off",
}
SILENT_DB = -60.0  # below this the mic is giving nothing at all

TALKING_WHILE_MUTED = "You're talking, but your mic is muted"

Message = dict[str, Any]


class Live:
    """Confirmed OBS state plus Mic Guard, for one OBS connection.

    `on_state(message)` gets the full state whenever it changes; `on_alert(message)`
    gets Mic Guard's alerts and the all-clear that ends one. Both must be quick.
    """

    def __init__(
        self,
        obs: ObsClient,
        mic_guard: MicGuardSettings,
        *,
        on_state: Callable[[Message], None],
        on_alert: Callable[[Message], None],
        clock: Callable[[], float] = time.monotonic,
        wall: Callable[[], float] = time.time,
    ):
        self.obs = obs
        self.settings = mic_guard
        self._on_state = on_state
        self._on_alert = on_alert
        self._clock = clock
        self._wall = wall

        self.scene = ""
        self.scenes: list[str] = []  # every scene, top to bottom as OBS shows them
        self.stream = "off"
        self.live_since: int | None = None
        self.recording = False
        self.replay: bool | None = None  # None: OBS has no replay buffer set up
        self.mic: str | None = None
        self.mic_muted = False
        self.desktop: str | None = None  # Desktop Audio, for the phone's Levels
        self.desktop_muted = False
        self.volumes: dict[str, int] = {}  # the mic's and desktop's, 0 to 100 as OBS's fader
        self.vertical: Vertical | None = None  # the vertical canvas, with its plugin
        self.alerts: dict[str, Message] = {}

        window = mic_guard.talk_seconds
        detector = TalkDetector(mic_guard.threshold_db, window=window, needed=window / 2)
        self.guard = MicGuard(detector)
        self._last_sound = clock()
        self._last_sent: Message | None = None
        self._listening: list[float] | None = None

    # Starting

    async def start(self) -> None:
        """Ask OBS what is on now, then follow its events."""
        obs = self.obs
        scene = await obs.call("GetCurrentProgramScene")
        self.scene = scene.get("currentProgramSceneName") or scene.get("sceneName") or ""
        self.scenes, _ = await obs.scene_list()
        stream = await obs.call("GetStreamStatus")
        if stream.get("outputActive"):
            self.stream = "live"
            self.live_since = int(self._wall() - stream.get("outputDuration", 0) / 1000)
        self.recording = bool((await obs.call("GetRecordStatus")).get("outputActive"))
        try:
            self.replay = bool((await obs.call("GetReplayBufferStatus")).get("outputActive"))
        except ObsRequestError:
            self.replay = None  # replay buffer not set up in OBS's settings
        await self._find_mic()
        await self._find_desktop()
        for name in (self.mic, self.desktop):
            await self._read_volume(name)
        self.vertical = await Vertical.find(obs, lambda: self._send_state(), self._wall)

        handlers = {
            "CurrentProgramSceneChanged": self._scene_changed,
            "SceneNameChanged": self._scene_renamed,
            "SceneListChanged": self._scene_list_changed,
            "StreamStateChanged": self._stream_changed,
            "RecordStateChanged": self._record_changed,
            "ReplayBufferStateChanged": self._replay_changed,
            "InputMuteStateChanged": self._mute_changed,
            "InputVolumeChanged": self._volume_changed,
            "InputNameChanged": self._input_renamed,
            "InputVolumeMeters": self._meters,
        }
        for event, handler in handlers.items():
            obs.on(event, handler)
        self._send_state(force=True)

    async def _find_mic(self) -> None:
        name = self.settings.source
        if not name:
            special = await self.obs.call("GetSpecialInputs")
            name = special.get("mic1") or ""
        if not name:
            self.mic = None
            return
        try:
            muted = await self.obs.call("GetInputMute", {"inputName": name})
        except ObsRequestError:
            self.mic = None  # named in settings, but not in OBS
            return
        self.mic = name
        self.mic_muted = bool(muted.get("inputMuted"))
        self.guard.muted = self.mic_muted

    async def _find_desktop(self) -> None:
        """Desktop Audio, as OBS's settings name it: the second slider on the phone."""
        special = await self.obs.call("GetSpecialInputs")
        name = special.get("desktop1") or ""
        if not name or name == self.mic:
            return
        try:
            muted = await self.obs.call("GetInputMute", {"inputName": name})
        except ObsRequestError:
            return
        self.desktop = name
        self.desktop_muted = bool(muted.get("inputMuted"))

    async def _read_volume(self, name: str | None) -> None:
        if not name:
            return
        try:
            answer = await self.obs.call("GetInputVolume", {"inputName": name})
        except ObsRequestError:
            return  # a source with no sound has no slider
        self.volumes[name] = fader_percent(_db(answer))

    # The state message

    def state(self) -> Message:
        if self.mic is None:
            mic = "none"
        else:
            mic = "muted" if self.mic_muted else "on"
        return {
            "v": VERSION,
            "type": "state",
            "obs": "connected",
            "scene": self.scene,
            "live": self.stream == "live",
            "stream": self.stream,
            "liveSince": self.live_since,
            "recording": self.recording,
            "replay": self.replay,
            "mic": mic,
            "micName": self.mic or "",
            "levels": self._levels(),
            "vertical": self.vertical.state() if self.vertical else None,
        }

    def _levels(self) -> list[Message]:
        """The phone's Levels: the mic and desktop audio, each as OBS confirmed it."""
        rows = []
        for which, name, muted in (
            ("mic", self.mic, self.mic_muted),
            ("desktop", self.desktop, self.desktop_muted),
        ):
            if name and name in self.volumes:
                rows.append(
                    {"which": which, "name": name, "muted": muted, "volume": self.volumes[name]}
                )
        return rows

    def _send_state(self, *, force: bool = False) -> None:
        message = self.state()
        if force or message != self._last_sent:
            self._last_sent = message
            self._on_state(message)

    def seconds_since_sound(self) -> float:
        """How long the mic has given no sound at all (for the check before going live)."""
        return max(0.0, self._clock() - self._last_sound)

    # Mic Guard answers from the phone

    def meant_it(self) -> None:
        """The streamer says the mute is on purpose."""
        self.guard.meant_it()
        self._clear("mic_guard")

    # Events

    def _scene_changed(self, data: dict[str, Any]) -> None:
        self.scene = data.get("sceneName", self.scene)
        self._send_state()

    def _scene_renamed(self, data: dict[str, Any]) -> None:
        old, new = data.get("oldSceneName"), data.get("sceneName", "")
        self.scenes = [new if name == old else name for name in self.scenes]
        if old == self.scene:
            self.scene = new or self.scene
            self._send_state()

    def _scene_list_changed(self, data: dict[str, Any]) -> None:
        listed = sorted(data.get("scenes") or [], key=lambda s: s.get("sceneIndex", 0))
        self.scenes = [s["sceneName"] for s in reversed(listed) if s.get("sceneName")]

    def _stream_changed(self, data: dict[str, Any]) -> None:
        state = data.get("outputState", "")
        self.stream = STREAM_WORDS.get(state, self.stream)
        if state == STARTED and self.live_since is None:
            self.live_since = int(self._wall())
            self._last_sound = self._clock()
        elif state == STOPPED:
            self.live_since = None
            self._clear("silent_mic")
        self._send_state()

    def _record_changed(self, data: dict[str, Any]) -> None:
        state = data.get("outputState", "")
        if state == STARTED:
            self.recording = True
        elif state == STOPPED:
            self.recording = False
        self._send_state()

    def _replay_changed(self, data: dict[str, Any]) -> None:
        self.replay = bool(data.get("outputActive"))
        self._send_state()

    def _mute_changed(self, data: dict[str, Any]) -> None:
        if self.desktop is not None and data.get("inputName") == self.desktop:
            self.desktop_muted = bool(data.get("inputMuted"))
            self._send_state()
            return
        if data.get("inputName") != self.mic:
            return
        self.mic_muted = bool(data.get("inputMuted"))
        self.guard.set_muted(self.mic_muted)
        self._last_sound = self._clock()
        if not self.mic_muted:
            self._clear("mic_guard")
        else:
            self._clear("silent_mic")
        self._send_state()

    def _volume_changed(self, data: dict[str, Any]) -> None:
        name = data.get("inputName")
        if name and name in (self.mic, self.desktop):
            self.volumes[name] = fader_percent(_db(data))
            self._send_state()

    def _input_renamed(self, data: dict[str, Any]) -> None:
        old, new = data.get("oldInputName"), data.get("inputName")
        if not old or not isinstance(new, str) or not new:
            return
        if old in self.volumes:
            self.volumes[new] = self.volumes.pop(old)
        if old == self.mic:
            self.mic = new
            self._send_state()
        elif old == self.desktop:
            self.desktop = new
            self._send_state()

    async def listen(self, seconds: float) -> list[float]:
        """The mic's levels for a few seconds, for the mic check in Setup. Nothing else is kept."""
        self._listening = []
        try:
            await asyncio.sleep(seconds)
            return self._listening
        finally:
            self._listening = None

    def retune(self, settings: MicGuardSettings) -> None:
        """New Mic Guard settings from Setup, without reconnecting."""
        self.settings = settings
        self.guard.detector.threshold_db = settings.threshold_db

    def _meters(self, data: dict[str, Any]) -> None:
        if self.mic is None:
            return
        level = None
        for meter in data.get("inputs") or []:
            if meter.get("inputName") == self.mic:
                level = input_peak_db(meter)
                break
        if level is None:
            level = -100.0  # OBS sends no meter for an input that is giving nothing
        if self._listening is not None:
            self._listening.append(level)
        if not self.settings.on:
            return
        now = self._clock()

        alert = self.guard.feed(now, level)
        if alert is not None:
            self._raise("mic_guard", TALKING_WHILE_MUTED)

        if level > SILENT_DB:
            self._last_sound = now
            self._clear("silent_mic")
        elif (
            self.stream == "live"
            and not self.mic_muted
            and now - self._last_sound >= self.settings.silent_minutes * 60
        ):
            minutes = self.settings.silent_minutes
            shown = f"{minutes:g} minute" + ("" if minutes == 1 else "s")
            self._raise(
                "silent_mic", f"Your mic has been silent for {shown}. Is it plugged in and on?"
            )

    # Alerts

    def _raise(self, kind: str, text: str) -> None:
        if kind in self.alerts:
            return
        message = {"v": VERSION, "type": "alert", "kind": kind, "text": text}
        self.alerts[kind] = message
        self._on_alert(message)

    def _clear(self, kind: str) -> None:
        if self.alerts.pop(kind, None) is not None:
            self._on_alert({"v": VERSION, "type": "alert_clear", "kind": kind})


def _db(data: dict[str, Any]) -> float:
    """An input's volume in dB from OBS's answer. Silence comes as no dB at all (OBS can't
    send minus infinity), so the multiplier says it then."""
    db = data.get("inputVolumeDb")
    if isinstance(db, (int, float)) and not isinstance(db, bool) and math.isfinite(db):
        return float(db)
    mul = data.get("inputVolumeMul")
    if isinstance(mul, (int, float)) and not isinstance(mul, bool) and mul > 0:
        return 20 * math.log10(mul)
    return -100.0
