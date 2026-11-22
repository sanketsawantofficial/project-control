"""'A new version is out': only when the person turns it on (Settings › Updates).

The app asks the download website for its version.json, once at start and every 6 hours,
and compares it with its own version. The request carries nothing about the person or
the laptop: no id, no version of ours, a plain client name. Nothing is downloaded or
installed by itself; the person downloads from the website as always.
"""

from __future__ import annotations

import asyncio
import logging
import re
from collections.abc import Callable
from typing import Any

import aiohttp

from project_control import __version__
from project_control.constants import WEBSITE

log = logging.getLogger(__name__)

EVERY_SECONDS = 6 * 60 * 60


def version_tuple(text: Any) -> tuple[int, ...]:
    """'0.10.2' -> (0, 10, 2); () if it isn't a version."""
    if not isinstance(text, str) or not re.fullmatch(r"\d{1,4}(\.\d{1,4}){1,3}", text):
        return ()
    return tuple(int(part) for part in text.split("."))


def is_newer(theirs: Any, ours: str = __version__) -> bool:
    found = version_tuple(theirs)
    return bool(found) and found > version_tuple(ours)


async def website_version(fetch: Callable[[str], Any] | None = None) -> str:
    """The newest version on the website, or "" if it can't be read."""
    url = f"{WEBSITE}/version.json"
    try:
        if fetch is not None:
            data = await fetch(url)
        else:
            timeout = aiohttp.ClientTimeout(total=8)
            headers = {"User-Agent": "update-check"}
            async with aiohttp.ClientSession(
                timeout=timeout, headers=headers, trust_env=True
            ) as session:
                async with session.get(url) as response:
                    if response.status != 200:
                        return ""
                    data = await response.json(content_type=None)
    except (TimeoutError, aiohttp.ClientError, OSError, ValueError):
        return ""
    version = data.get("version") if isinstance(data, dict) else None
    return version if version_tuple(version) else ""


class UpdateCheck:
    def __init__(self, on_change: Callable[[], None]):
        self.on_change = on_change
        self.newer = ""  # a newer version on the website, once found
        self.fetch: Callable[[str], Any] | None = None  # tests give a stand-in
        self._task: asyncio.Task[None] | None = None

    def info(self) -> dict[str, Any]:
        return {"newer": self.newer, "website": WEBSITE}

    def turn(self, on: bool) -> None:
        if on and self._task is None:
            self._task = asyncio.get_running_loop().create_task(self._run())
        elif not on and self._task is not None:
            self._task.cancel()
            self._task = None
            if self.newer:
                self.newer = ""
                self.on_change()

    async def check_now(self) -> None:
        found = await website_version(self.fetch)
        newer = found if is_newer(found) else ""
        if newer != self.newer:
            self.newer = newer
            self.on_change()

    async def _run(self) -> None:
        while True:
            await self.check_now()
            await asyncio.sleep(EVERY_SECONDS)
