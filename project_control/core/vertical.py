"""Vertical streams: the vertical canvas of the Aitum Vertical plugin for OBS.

Many streamers send a second, 9:16 stream (TikTok, Shorts, Reels) from the same OBS with
this plugin. It answers through obs-websocket as the vendor "aitum-vertical-canvas"; the
requests and events below are the ones in its source (vertical-canvas.cpp). What the
phone shows (vertical scene, live, recording) comes only from the plugin's own reports.

If OBS's whole canvas is vertical (1080x1920), nothing here is needed: those are simply
the scenes. Not tested on a real OBS yet; the owner's test steps cover it.
"""

from __future__ import annotations

import asyncio
import time
from collections.abc import Callable
from typing import Any

from project_control.obs.client import ObsClient, ObsError

VENDOR = "aitum-vertical-canvas"


class Vertical:
    def __init__(self, obs: ObsClient, on_change: Callable[[], None], wall=time.time):
        self.obs = obs
        self._on_change = on_change
        self._wall = wall
        self.scenes: list[str] = []
        self.scene = ""
        self.streaming = False
        self.live_since: int | None = None
        self.recording = False
        self.backtrack = False  # the plugin's replay buffer
        self._saved = asyncio.Event()

    @classmethod
    async def find(
        cls, obs: ObsClient, on_change: Callable[[], None], wall=time.time
    ) -> Vertical | None:
        """The vertical canvas, if OBS has the plugin; None otherwise."""
        try:
            version = await obs.vendor(VENDOR, "version", timeout=2.0)
        except (ObsError, TimeoutError):
            return None
        if not version.get("success"):
            return None
        vertical = cls(obs, on_change, wall)
        await vertical.refresh()
        obs.on("VendorEvent", vertical._event)
        return vertical

    async def call(self, request: str, data: dict[str, Any] | None = None) -> dict[str, Any]:
        return await self.obs.vendor(VENDOR, request, data)

    async def refresh(self) -> None:
        """Its scenes, the one on air and what's running, as the plugin says now."""
        listed = await self.call("get_scenes")
        self.scenes = [str(s.get("name")) for s in listed.get("scenes") or [] if s.get("name")]
        self.scene = str((await self.call("current_scene")).get("scene") or "")
        status = await self.call("status")
        if status.get("success"):
            if status.get("streaming") and not self.streaming:
                self.live_since = int(self._wall())  # the plugin doesn't say since when
            self.streaming = bool(status.get("streaming"))
            self.recording = bool(status.get("recording"))
            self.backtrack = bool(status.get("backtrack"))

    def state(self) -> dict[str, Any]:
        return {
            "scene": self.scene,
            "live": self.streaming,
            "liveSince": self.live_since if self.streaming else None,
            "recording": self.recording,
            "backtrack": self.backtrack,
        }

    def _event(self, data: dict[str, Any]) -> None:
        if data.get("vendorName") != VENDOR:
            return
        kind = data.get("eventType")
        body = data.get("eventData") or {}
        if kind == "switch_scene":
            self.scene = str(body.get("new_scene") or self.scene)
        elif kind == "streaming_started":
            self.streaming, self.live_since = True, int(self._wall())
        elif kind == "streaming_stopped":
            self.streaming, self.live_since = False, None
        elif kind == "recording_started":
            self.recording = True
        elif kind == "recording_stopped":
            self.recording = False
        elif kind == "backtrack_started":
            self.backtrack = True
        elif kind == "backtrack_stopped":
            self.backtrack = False
        elif kind == "backtrack_saved":
            self._saved.set()
            return
        else:
            return  # "starting", "stopping" and others: wait for what actually happened
        self._on_change()

    async def save_clip(self, seconds: float = 3.0) -> bool:
        """Ask for a vertical clip and wait for the plugin to say it saved one."""
        self._saved.clear()
        await self.call("save_backtrack")
        try:
            await asyncio.wait_for(self._saved.wait(), seconds)
        except TimeoutError:
            return False
        return True
