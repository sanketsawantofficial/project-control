"""Scene pictures on the phone's scene keys: small, slow, and only when asked for.

Off unless a phone turns them on (its Look sheet). A phone that wants them says so when it
opens and again every 30 seconds while its screen is on; when no phone has asked for 45
seconds, the laptop stops asking OBS for pictures. While on, OBS makes one small picture
(192 x 108, a rough JPEG) every 1.5 seconds, taking the deck's scenes in turn with the
scene on air every other time: light for an old laptop, and never in the stream's path
(OBS reads its own picture; nothing is added to a scene).
"""

from __future__ import annotations

import asyncio
import time
from collections.abc import Callable
from typing import TYPE_CHECKING, Any

from project_control.obs.client import ObsError

if TYPE_CHECKING:
    from project_control.obs.client import ObsClient

WIDTH, HEIGHT = 192, 108
QUALITY = 40
EVERY_SECONDS = 1.5
WANTED_FOR_SECONDS = 45.0
MAX_BYTES = 60_000  # a picture bigger than this isn't sent
PREFIXES = ("data:image/jpeg;base64,", "data:image/png;base64,")


class Previews:
    def __init__(
        self,
        obs: Callable[[], ObsClient | None],
        scenes: Callable[[], list[str]],
        on_air: Callable[[], str],
        send: Callable[[dict[str, Any]], None],
        clock: Callable[[], float] = time.monotonic,
    ):
        self.obs = obs
        self.scenes = scenes
        self.on_air = on_air
        self.send = send
        self.clock = clock
        self.every = EVERY_SECONDS
        self._asked_at: float | None = None
        self._turn = 0
        self._task: asyncio.Task[None] | None = None

    @property
    def wanted(self) -> bool:
        return self._asked_at is not None and self.clock() - self._asked_at < WANTED_FOR_SECONDS

    def ask(self, on: bool) -> None:
        """A phone wants pictures (again), or no more."""
        if not on:
            self._asked_at = None
            return
        self._asked_at = self.clock()
        if self._task is None or self._task.done():
            self._task = asyncio.get_running_loop().create_task(self._run())

    async def stop(self) -> None:
        if self._task is not None:
            self._task.cancel()
            try:
                await self._task
            except asyncio.CancelledError:
                pass
            self._task = None

    def next_scene(self) -> str:
        scenes = [s for s in self.scenes() if s]
        if not scenes:
            return ""
        self._turn += 1
        air = self.on_air()
        if air in scenes and self._turn % 2 == 0:
            return air  # the scene on air, every other picture
        return scenes[(self._turn // 2) % len(scenes)]

    async def take(self, scene: str) -> str:
        """One picture of a scene as a data: address, or "" if OBS couldn't."""
        obs = self.obs()
        if obs is None or not scene:
            return ""
        try:
            answer = await obs.call(
                "GetSourceScreenshot",
                {
                    "sourceName": scene,
                    "imageFormat": "jpg",
                    "imageWidth": WIDTH,
                    "imageHeight": HEIGHT,
                    "imageCompressionQuality": QUALITY,
                },
            )
        except ObsError:
            return ""
        image = str(answer.get("imageData") or "")
        if not image.startswith(PREFIXES) or len(image) > MAX_BYTES:
            return ""
        return image

    async def _run(self) -> None:
        while self.wanted:
            scene = self.next_scene()
            image = await self.take(scene)
            if image:
                self.send({"type": "preview", "scene": scene, "image": image})
            await asyncio.sleep(self.every)
        self._task = None
