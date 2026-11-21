"""The sound board: the person's own sounds, played on stream from the phone.

The library lives on this laptop only (the sounds folder next to the settings, and
sounds.json listing them). Sounds come from the person's own files; nothing is bundled
and nothing is uploaded anywhere.

Playing goes into OBS by default: one media source, named after the app, sits in the
scene on air (added there the first time a sound plays in a scene) and is set to
"monitor and output", so viewers hear the sound and so does the streamer, with no desktop
audio capture needed. Without OBS, or if the person chooses, a sound plays on this
laptop's speakers instead.
"""

from __future__ import annotations

import json
import re
import secrets
from collections.abc import Callable
from dataclasses import asdict, dataclass, replace
from pathlib import Path
from typing import TYPE_CHECKING, Any

from project_control import APP_NAME
from project_control.core.actions import LaptopActionError, Outcome
from project_control.obs.client import ObsRequestError
from project_control.utils.files import write_whole_file

if TYPE_CHECKING:
    from project_control.obs.client import ObsClient

KINDS = {".mp3", ".wav", ".ogg", ".m4a", ".flac"}
MAX_BYTES = 15 * 1024 * 1024  # one sound; a meme clip is far smaller
MAX_SOUNDS = 60
MAX_NAME = 30
SOURCE_NAME = f"{APP_NAME} sounds"  # the one media source in OBS
MONITOR_AND_OUTPUT = "OBS_MONITORING_TYPE_MONITOR_AND_OUTPUT"
RESTART = "OBS_WEBSOCKET_MEDIA_INPUT_ACTION_RESTART"
STOP = "OBS_WEBSOCKET_MEDIA_INPUT_ACTION_STOP"


@dataclass(frozen=True)
class Sound:
    id: str
    name: str
    file: str  # the file's name inside the sounds folder
    volume: int = 100  # percent

    def info(self) -> dict[str, Any]:
        """What a phone sees: never a file or a path."""
        return {"id": self.id, "name": self.name}


def clean_name(text: Any) -> str:
    return " ".join(str(text or "").split())[:MAX_NAME]


class SoundLibrary:
    def __init__(self, folder: Path | None):
        self.folder = folder
        self.sounds: list[Sound] = []
        if folder is not None:
            self._read()

    @property
    def _list_file(self) -> Path:
        assert self.folder is not None
        return self.folder / "sounds.json"

    def _read(self) -> None:
        try:
            data = json.loads(self._list_file.read_text(encoding="utf-8"))
        except (OSError, ValueError):
            return
        for raw in data.get("sounds", []) if isinstance(data, dict) else []:
            try:
                sound = Sound(
                    str(raw["id"]),
                    clean_name(raw["name"]),
                    Path(str(raw["file"])).name,
                    max(0, min(100, int(raw.get("volume", 100)))),
                )
            except (KeyError, TypeError, ValueError):
                continue
            if self.path(sound).is_file():
                self.sounds.append(sound)

    def _save(self) -> None:
        if self.folder is None:
            return
        self.folder.mkdir(parents=True, exist_ok=True)
        body = {"version": 1, "sounds": [asdict(sound) for sound in self.sounds]}
        write_whole_file(self._list_file, json.dumps(body, indent=1) + "\n")

    def path(self, sound: Sound) -> Path:
        assert self.folder is not None
        return self.folder / sound.file

    def get(self, sound_id: Any) -> Sound | None:
        return next((s for s in self.sounds if s.id == sound_id), None)

    def add(self, name: Any, original: str, data: bytes) -> Sound:
        """A new sound from a file the person picked. Raises ValueError with the reason."""
        if self.folder is None:
            raise ValueError("Sounds can't be kept here")
        kind = Path(original).suffix.lower()
        if kind not in KINDS:
            raise ValueError("Pick an MP3, WAV, OGG, M4A or FLAC file")
        if not data:
            raise ValueError("That file is empty")
        if len(data) > MAX_BYTES:
            raise ValueError("That file is too big: 15 MB at most")
        if len(self.sounds) >= MAX_SOUNDS:
            raise ValueError(f"{MAX_SOUNDS} sounds at most. Delete one first")
        sound_id = secrets.token_hex(4)
        title = clean_name(name) or clean_name(re.sub(r"[_-]+", " ", Path(original).stem))
        sound = Sound(sound_id, title or "Sound", f"{sound_id}{kind}")
        self.folder.mkdir(parents=True, exist_ok=True)
        self.path(sound).write_bytes(data)
        self.sounds.append(sound)
        self._save()
        return sound

    def change(self, sound_id: Any, name: Any = None, volume: Any = None) -> Sound | None:
        sound = self.get(sound_id)
        if sound is None:
            return None
        if name is not None and clean_name(name):
            sound = replace(sound, name=clean_name(name))
        if volume is not None:
            try:
                sound = replace(sound, volume=max(0, min(100, int(volume))))
            except (TypeError, ValueError):
                pass
        self.sounds = [sound if s.id == sound_id else s for s in self.sounds]
        self._save()
        return sound

    def move(self, sound_id: Any, to: Any) -> bool:
        sound = self.get(sound_id)
        if sound is None or not isinstance(to, int):
            return False
        self.sounds.remove(sound)
        self.sounds.insert(max(0, min(len(self.sounds), to)), sound)
        self._save()
        return True

    def delete(self, sound_id: Any) -> bool:
        sound = self.get(sound_id)
        if sound is None:
            return False
        self.sounds = [s for s in self.sounds if s.id != sound_id]
        try:
            self.path(sound).unlink()
        except OSError:
            pass
        self._save()
        return True


class SoundPlayer:
    """Plays a sound into OBS (viewers hear it) or on the laptop's speakers."""

    def __init__(
        self,
        library: SoundLibrary,
        obs: Callable[[], ObsClient | None],
        program_scene: Callable[[], str],
        play_on_laptop: Callable[[str], Any],
    ):
        self.library = library
        self.obs = obs
        self.program_scene = program_scene
        self.play_on_laptop = play_on_laptop

    async def play(self, sound_id: Any, into_obs: bool = True) -> Outcome:
        sound = self.library.get(sound_id)
        if sound is None:
            return Outcome(False, "That sound isn't there any more")
        path = str(self.library.path(sound))
        obs = self.obs() if into_obs else None
        if obs is not None:
            try:
                await self._into_obs(obs, path, sound.volume)
                return Outcome(True, f"Playing {sound.name}")
            except ObsRequestError as error:
                return Outcome(False, f"OBS didn't play it: {error}")
        try:
            await self.play_on_laptop(path)
        except LaptopActionError as error:
            return Outcome(False, str(error))
        return Outcome(True, f"Playing {sound.name} on this laptop")

    async def stop(self) -> Outcome:
        obs = self.obs()
        if obs is None:
            return Outcome(False, "Stop works for sounds playing in OBS")
        try:
            await obs.call(
                "TriggerMediaInputAction", {"inputName": SOURCE_NAME, "mediaAction": STOP}
            )
        except ObsRequestError:
            return Outcome(True, "No sound playing")
        return Outcome(True, "Sounds stopped")

    async def _into_obs(self, obs: ObsClient, path: str, volume: int) -> None:
        # The scene on air, as OBS says now (a scene change may be on its way to us).
        current = await obs.call("GetCurrentProgramScene")
        scene = current.get("currentProgramSceneName") or current.get("sceneName") or ""
        scene = scene or self.program_scene()
        names = {i["inputName"] for i in (await obs.call("GetInputList")).get("inputs") or []}
        settings = {
            "local_file": path,
            "is_local_file": True,
            "looping": False,
            "restart_on_activate": False,
            "close_when_inactive": False,
        }
        if SOURCE_NAME not in names:
            await obs.call(
                "CreateInput",
                {
                    "sceneName": scene,
                    "inputName": SOURCE_NAME,
                    "inputKind": "ffmpeg_source",
                    "inputSettings": settings,
                    "sceneItemEnabled": True,
                },
            )
            # Viewers hear it, and so does the streamer in their headphones.
            await obs.call(
                "SetInputAudioMonitorType",
                {"inputName": SOURCE_NAME, "monitorType": MONITOR_AND_OUTPUT},
            )
        else:
            try:
                await obs.call("GetSceneItemId", {"sceneName": scene, "sourceName": SOURCE_NAME})
            except ObsRequestError:  # a scene it hasn't been in yet
                await obs.call(
                    "CreateSceneItem",
                    {"sceneName": scene, "sourceName": SOURCE_NAME, "sceneItemEnabled": True},
                )
            await obs.call(
                "SetInputSettings", {"inputName": SOURCE_NAME, "inputSettings": settings}
            )
        await obs.call(
            "SetInputVolume", {"inputName": SOURCE_NAME, "inputVolumeMul": max(0.0, volume / 100)}
        )
        await obs.call(
            "TriggerMediaInputAction", {"inputName": SOURCE_NAME, "mediaAction": RESTART}
        )
