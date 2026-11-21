"""The phone's Audio page: OBS's sound sources, with their volume and mute.

Everything shown comes from OBS (never guessed): the list and each volume are read at
start and kept up to date from OBS's own events; a phone's change is a request to OBS,
and the phone shows the new volume when OBS says it changed. Only sources that have
sound are listed, and not the app's own sound board source (its volume is set on every
play).
"""

from __future__ import annotations

import math
from collections.abc import Callable
from typing import TYPE_CHECKING, Any

from project_control.core.sounds import SOURCE_NAME
from project_control.obs.client import ObsRequestError

if TYPE_CHECKING:
    from project_control.obs.client import ObsClient

MAX_SOURCES = 12
QUIETEST_DB = -100.0  # OBS's own floor: silence
LOUDEST_DB = 0.0  # the phone never boosts above what the source gives


class Mixer:
    def __init__(self, obs: ObsClient, on_change: Callable[[], None]):
        self.obs = obs
        self.on_change = on_change
        self.sources: dict[str, dict[str, Any]] = {}  # name -> {"db", "muted"}, in OBS's order

    async def start(self) -> None:
        await self.refresh()
        handlers = {
            "InputVolumeChanged": self._volume_changed,
            "InputMuteStateChanged": self._mute_changed,
            "InputNameChanged": self._renamed,
            "InputCreated": self._list_changed,
            "InputRemoved": self._list_changed,
        }
        for event, handler in handlers.items():
            self.obs.on(event, handler)
        self._handlers = handlers

    def stop(self) -> None:
        for event, handler in getattr(self, "_handlers", {}).items():
            self.obs.off(event, handler)

    async def refresh(self) -> None:
        found: dict[str, dict[str, Any]] = {}
        inputs = (await self.obs.call("GetInputList")).get("inputs") or []
        for item in inputs:
            name = item.get("inputName")
            if not name or name == SOURCE_NAME or len(found) >= MAX_SOURCES:
                continue
            try:
                volume = await self.obs.call("GetInputVolume", {"inputName": name})
                muted = await self.obs.call("GetInputMute", {"inputName": name})
            except ObsRequestError:
                continue  # a source with no sound (a camera, a picture…)
            found[name] = {
                "db": _db(volume.get("inputVolumeDb")),
                "muted": bool(muted.get("inputMuted")),
            }
        self.sources = found

    def info(self) -> list[dict[str, Any]]:
        return [{"name": name, **values} for name, values in self.sources.items()]

    async def set_volume(self, name: Any, db: Any) -> bool:
        if name not in self.sources:
            return False
        try:
            wanted = float(db)
        except (TypeError, ValueError):
            return False
        if math.isnan(wanted):
            return False
        wanted = max(QUIETEST_DB, min(LOUDEST_DB, wanted))
        await self.obs.call("SetInputVolume", {"inputName": name, "inputVolumeDb": wanted})
        return True

    async def toggle_mute(self, name: Any) -> bool:
        if name not in self.sources:
            return False
        await self.obs.call("ToggleInputMute", {"inputName": name})
        return True

    # OBS's events: the only way the list changes

    def _volume_changed(self, data: dict[str, Any]) -> None:
        name = data.get("inputName")
        if name in self.sources:
            self.sources[name]["db"] = _db(data.get("inputVolumeDb"))
            self.on_change()

    def _mute_changed(self, data: dict[str, Any]) -> None:
        name = data.get("inputName")
        if name in self.sources:
            self.sources[name]["muted"] = bool(data.get("inputMuted"))
            self.on_change()

    def _renamed(self, data: dict[str, Any]) -> None:
        old, new = data.get("oldInputName"), data.get("inputName")
        if old in self.sources and new:
            self.sources = {(new if n == old else n): v for n, v in self.sources.items()}
            self.on_change()

    def _list_changed(self, _: dict[str, Any]) -> None:
        import asyncio

        async def again() -> None:
            try:
                await self.refresh()
            except ObsRequestError:
                return
            self.on_change()

        asyncio.get_running_loop().create_task(again())


def _db(value: Any) -> float:
    try:
        db = float(value)
    except (TypeError, ValueError):
        return QUIETEST_DB
    if math.isnan(db) or db < QUIETEST_DB:
        return QUIETEST_DB
    return round(db, 1)
