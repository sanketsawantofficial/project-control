"""Carries out a key press, Panic and Undo, and says what happened in plain words.

Every answer comes after OBS has confirmed it ("never guess"). OBS steps go through
ObsClient; laptop steps (sounds, music keys, shortcuts, apps, websites) go through the
Laptop interface, so tests run on Linux with FakeLaptop and the Windows code plugs in
later.
"""

import asyncio
import ntpath
from collections.abc import Callable, Iterable, Sequence
from dataclasses import dataclass, field
from typing import Any, Protocol

from project_control.core.registry import REGISTRY, VOLUME_STEP_DB, ActionType
from project_control.core.settings import PANIC_ACTIONS, Action
from project_control.obs.client import (
    STATUS_OUTPUT_NOT_RUNNING,
    STATUS_OUTPUT_RUNNING,
    STATUS_RESOURCE_NOT_FOUND,
    STATUS_STUDIO_MODE_NOT_ACTIVE,
    ObsClient,
    ObsClosed,
    ObsRequestError,
)

CUT_KIND = "cut_transition"


@dataclass(frozen=True)
class Outcome:
    """The answer to one press: whether it worked, and a short message for the phone.
    `check` lists what stopped a stream starting (core/precheck.py), for the phone to show
    with its fixes; None when no check was made."""

    ok: bool
    text: str
    check: tuple[dict[str, Any], ...] | None = None


class LaptopActionError(Exception):
    """A laptop step failed. The message is plain English for the phone."""


class Laptop(Protocol):
    """What the laptop itself can do. The Windows version comes with the tray app."""

    async def play_sound(self, file: str) -> None: ...
    async def media(self, key: str) -> None: ...
    async def hotkey(self, keys: str) -> None: ...
    async def open_app(self, path: str) -> None: ...
    async def open_website(self, url: str) -> None: ...
    async def type_text(self, text: str) -> None: ...
    async def lock(self) -> None: ...
    async def mic_everywhere(self, change: str) -> bool | None:
        """Windows' own microphone mute, for every app: "toggle", "mute" or "unmute".
        Whether it is muted now, read back afterwards; None if there is no microphone."""
        ...

    async def focus_app(self, targets: tuple[str, ...]) -> bool:
        """Bring the first open window matching a target to the front ("teams.exe", or
        "chrome.exe|Meet" for a browser window whose title has "Meet"). False if none."""
        ...

    async def front_app(self) -> str:
        """The file name of the program in front ("zoom.exe"), or "". Nothing else."""
        ...

    async def running_apps(self) -> list[str]:
        """File names of programs with a window open, for picking one in the app."""
        ...


@dataclass
class FakeLaptop:
    """Remembers what it was asked to do. Put a method name in `fail` to make it fail."""

    calls: list[tuple[str, str]] = field(default_factory=list)
    fail: dict[str, str] = field(default_factory=dict)
    open_apps: tuple[str, ...] | None = None  # None: every app counts as open
    front: str = ""  # the program in front, for decks that switch by themselves
    mic_muted: bool | None = False  # Windows' own mic mute; None: no microphone

    async def front_app(self) -> str:
        return self.front

    async def running_apps(self) -> list[str]:
        return list(self.open_apps or ())

    async def _do(self, name: str, value: str) -> None:
        if name in self.fail:
            raise LaptopActionError(self.fail[name])
        self.calls.append((name, value))

    async def play_sound(self, file: str) -> None:
        await self._do("play_sound", file)

    async def media(self, key: str) -> None:
        await self._do("media", key)

    async def hotkey(self, keys: str) -> None:
        await self._do("hotkey", keys)

    async def open_app(self, path: str) -> None:
        await self._do("open_app", path)

    async def open_website(self, url: str) -> None:
        await self._do("open_website", url)

    async def type_text(self, text: str) -> None:
        await self._do("type_text", text)

    async def lock(self) -> None:
        await self._do("lock", "")

    async def mic_everywhere(self, change: str) -> bool | None:
        await self._do("mic_everywhere", change)
        if self.mic_muted is None:
            return None
        self.mic_muted = {"toggle": not self.mic_muted, "mute": True, "unmute": False}[change]
        return self.mic_muted

    async def focus_app(self, targets: tuple[str, ...]) -> bool:
        await self._do("focus_app", ",".join(targets))
        if self.open_apps is None:
            return True
        names = {t.split("|")[0].lower() for t in targets}
        return any(app.lower() in names for app in self.open_apps)


# The laptop's microphone for every app (Windows' own mute): action -> change
MIC_EVERYWHERE = {"mic.all.toggle": "toggle", "mic.all.mute": "mute", "mic.all.unmute": "unmute"}

MEDIA_WORDS = {
    "play_pause": "Play/pause",
    "next": "Next track",
    "previous": "Previous track",
    "volume_up": "Volume up",
    "volume_down": "Volume down",
    "volume_mute": "Sound on/off",
}

Request = tuple[str, dict[str, Any] | None]


class ActionRunner:
    """Runs actions against one OBS connection and one laptop."""

    def __init__(self, obs: ObsClient | None, laptop: Laptop, *, timeout: float = 2.0):
        self.obs = obs
        self.laptop = laptop
        self.timeout = timeout
        self._undo: list[Request] = []
        self._lock = asyncio.Lock()  # Panic and Undo never overlap
        # The key running its steps now, if any: Panic stops it, and only one runs at once.
        self._running: tuple[str, asyncio.Event] | None = None
        # The check before going live (set by the hub): what stops "start stream", if any.
        # Called with vertical=True for the vertical stream.
        self.before_live: Callable[..., list[Any]] | None = None
        # The vertical canvas (core/vertical.py), when OBS has its plugin (set by the hub).
        self.vertical: Callable[[], Any] = lambda: None

    @property
    def can_undo(self) -> bool:
        return bool(self._undo)

    # One key

    async def run(self, action: Action, *, checked: bool = False) -> Outcome:
        """Carry out one key's action. Laptop steps work even while OBS is closed.
        `checked`: the person saw the check before going live and chose to go anyway."""
        kind = REGISTRY.get(action.do)
        if self.obs is None and (kind is None or kind.needs_obs):
            return Outcome(False, "OBS is closed")
        starts = action.do in ("stream.start", "vertical.stream.start")
        if starts and not checked and self.before_live is not None:
            vertical = action.do == "vertical.stream.start"
            found = [check for check in self.before_live(vertical=vertical) if not check.ok]
            if found:
                held = tuple(check.to_dict() for check in found)
                return Outcome(False, "Not live yet: " + found[0].words, held)
        try:
            return await self._run(action)
        except ObsRequestError as error:
            return Outcome(False, _refusal(action, error))
        except LaptopActionError as error:
            return Outcome(False, str(error))
        except ObsClosed:
            return Outcome(False, "OBS is closed")
        except TimeoutError:
            return Outcome(False, "OBS didn't answer in time")

    # A key with several steps

    async def run_steps(
        self,
        name: str,
        steps: Sequence[Action],
        on_step: Callable[[int, int, float], None] | None = None,
    ) -> Outcome:
        """Run a key's steps in order, each after the last one finished. Stops at the
        first step that fails, and when Panic is pressed. `on_step(number, of, wait)`
        says which step is starting (wait: its seconds, or 0)."""
        if self._running is not None:
            return Outcome(False, f"{self._running[0]} is still running its steps")
        stop = asyncio.Event()
        self._running = (name, stop)
        total = len(steps)
        try:
            for number, step in enumerate(steps, 1):
                seconds = float(step.fields["seconds"]) if step.do == "wait" else 0.0
                if on_step is not None:
                    on_step(number, total, seconds)
                if step.do == "wait":
                    try:
                        await asyncio.wait_for(stop.wait(), seconds)
                    except TimeoutError:
                        continue
                if stop.is_set():
                    return Outcome(False, f"Stopped by Panic at step {number} of {total}")
                outcome = await self.run(step)
                if not outcome.ok:
                    words = f"Step {number} of {total}: {outcome.text}"
                    return Outcome(False, words, outcome.check)
            return Outcome(True, f"{name}: done")
        finally:
            self._running = None

    def stop_steps(self) -> None:
        """Panic: the key running its steps stops before its next one."""
        if self._running is not None:
            self._running[1].set()

    async def _run(self, action: Action) -> Outcome:
        do, f = action.do, action.fields
        call = self._call
        if do == "wait":
            seconds = float(f["seconds"])
            await asyncio.sleep(seconds)
            return Outcome(True, f"Waited {seconds:g} s")
        if do.startswith("vertical."):
            return await self._vertical(do, f)
        if do == "scene":
            if f.get("transition") == "cut":
                cut, before = await self._cut_and_current()
                switch: Request = ("SetCurrentProgramScene", _scene(f))
                if cut and cut != before:
                    results = await self.obs.batch(
                        [("SetCurrentSceneTransition", {"transitionName": cut}), switch],
                        timeout=self.timeout,
                    )
                    # The streamer's own transition goes back after the switch, as in Panic.
                    await call("SetCurrentSceneTransition", {"transitionName": before})
                    failed = [r for r in results if not _succeeded(r)]
                    if failed:
                        raise _as_error(failed[0])
                else:
                    await call(*switch)
            else:
                await call("SetCurrentProgramScene", _scene(f))
            return Outcome(True, f"Switched to {f['name']}")
        if do in ("mute", "unmute"):
            await call("SetInputMute", {**_input(f), "inputMuted": do == "mute"})
            return Outcome(True, _mute_words(f["source"], do == "mute"))
        if do == "mute.toggle":
            muted = (await call("ToggleInputMute", _input(f))).get("inputMuted")
            return Outcome(True, _mute_words(f["source"], bool(muted)))
        if do in ("hide", "show", "show.toggle"):
            scene = f.get("scene") or await self._current_scene()
            item_id, enabled = await self._find_item(scene, f)
            if item_id is None:
                return Outcome(False, f"{f['source']} not found in {scene}")
            show = (do == "show") if do != "show.toggle" else not enabled
            await call(
                "SetSceneItemEnabled",
                {"sceneName": scene, "sceneItemId": item_id, "sceneItemEnabled": show},
            )
            return Outcome(True, f"{f['source']} {'showing' if show else 'hidden'}")
        if do == "stream.start":
            await call("StartStream")
            return Outcome(True, "Stream starting")
        if do == "stream.stop":
            await call("StopStream")
            return Outcome(True, "Stream ending")
        if do == "record.toggle":
            recording = (await call("GetRecordStatus")).get("outputActive")
            do = "record.stop" if recording else "record.start"
        if do == "record.start":
            await call("StartRecord")
            return Outcome(True, "Recording")
        if do == "record.stop":
            await call("StopRecord")
            return Outcome(True, "Recording stopped")
        if do == "replay.save":
            await call("SaveReplayBuffer")
            return Outcome(True, "Clip saved")
        if do in OBS_MORE:
            return await self._obs_more(do, f)
        if do == "sound":
            await self.laptop.play_sound(f["file"])
            return Outcome(True, f"Playing {_file_name(f['file'])}")
        if do == "media":
            await self.laptop.media(f["key"])
            return Outcome(True, MEDIA_WORDS[f["key"]])
        if do == "hotkey":
            await self.laptop.hotkey(f["keys"])
            return Outcome(True, f"Pressed {f['keys']}")
        if do == "app":
            await self.laptop.open_app(f["path"])
            return Outcome(True, f"Opened {_file_name(f['path'])}")
        if do == "website":
            await self.laptop.open_website(f["url"])
            return Outcome(True, "Website opened")
        if do == "text":
            await self.laptop.type_text(f["text"])
            return Outcome(True, "Typed")
        if do in ("folder", "file"):
            await self.laptop.open_app(f["path"])
            return Outcome(True, f"Opened {_file_name(f['path'])}")
        if do == "lock":
            await self.laptop.lock()
            return Outcome(True, "Locked")
        if do in MIC_EVERYWHERE:
            muted = await self.laptop.mic_everywhere(MIC_EVERYWHERE[do])
            if muted is None:
                return Outcome(False, "No microphone on this laptop")
            # What Windows read back, never what was asked.
            return Outcome(True, "Mic muted for every app" if muted else "Mic on for every app")
        kind = REGISTRY.get(do)
        if kind is not None and kind.keys:
            return await self._micro(kind)
        return Outcome(False, f"This key can't do {do!r} yet")

    async def _obs_more(self, do: str, f: dict[str, str]) -> Outcome:
        """Volume, filters, Studio Mode, the virtual camera, pausing and chapters. The words
        come from what OBS answers, never from what was asked."""
        call = self._call
        if do in ("volume.up", "volume.down"):
            now = float((await call("GetInputVolume", _input(f))).get("inputVolumeDb", 0.0))
            step = VOLUME_STEP_DB if do == "volume.up" else -VOLUME_STEP_DB
            target = max(-100.0, min(0.0, now + step))  # never louder than as recorded
            await call("SetInputVolume", {**_input(f), "inputVolumeDb": target})
            confirmed = float((await call("GetInputVolume", _input(f))).get("inputVolumeDb", 0.0))
            return Outcome(True, f"{f['source']}: {_db_words(confirmed)}")
        if do == "filter.toggle":
            where = {"sourceName": f["source"], "filterName": f["filter"]}
            try:
                on = bool((await call("GetSourceFilter", where)).get("filterEnabled"))
            except ObsRequestError as error:
                if error.code == STATUS_RESOURCE_NOT_FOUND:
                    return Outcome(False, f"{f['filter']} not found on {f['source']}")
                raise
            await call("SetSourceFilterEnabled", {**where, "filterEnabled": not on})
            on = bool((await call("GetSourceFilter", where)).get("filterEnabled"))
            return Outcome(True, f"{f['filter']} {'on' if on else 'off'}")
        if do == "studio.toggle":
            on = bool((await call("GetStudioModeEnabled")).get("studioModeEnabled"))
            await call("SetStudioModeEnabled", {"studioModeEnabled": not on})
            on = bool((await call("GetStudioModeEnabled")).get("studioModeEnabled"))
            return Outcome(True, f"Studio Mode {'on' if on else 'off'}")
        if do == "studio.transition":
            try:
                await call("TriggerStudioModeTransition")
            except ObsRequestError as error:
                if error.code == STATUS_STUDIO_MODE_NOT_ACTIVE:
                    return Outcome(False, "Studio Mode is off")
                raise
            return Outcome(True, "Transition")
        if do == "virtualcam.toggle":
            on = bool((await call("ToggleVirtualCam")).get("outputActive"))
            return Outcome(True, f"Virtual camera {'on' if on else 'off'}")
        if do == "record.pause.toggle":
            try:
                await call("ToggleRecordPause")
            except ObsRequestError as error:
                if error.code == STATUS_OUTPUT_NOT_RUNNING:
                    return Outcome(False, "You're not recording")
                raise
            paused = bool((await call("GetRecordStatus")).get("outputPaused"))
            return Outcome(True, "Recording paused" if paused else "Recording again")
        # chapter.add: a mark in the recording, for finding the moment later
        try:
            await call("CreateRecordChapter")
        except ObsRequestError as error:
            if error.code == STATUS_OUTPUT_NOT_RUNNING:
                return Outcome(False, "You're not recording")
            return Outcome(False, "OBS can't mark it: it needs OBS 30.2+, recording Hybrid MP4")
        return Outcome(True, "Moment marked")

    async def _vertical(self, do: str, f: dict[str, str]) -> Outcome:
        """The vertical canvas (Aitum Vertical plugin). Words come from what it confirms."""
        vertical = self.vertical()
        if vertical is None:
            return Outcome(False, "No vertical canvas in OBS: it needs the Aitum Vertical plugin")
        if do == "vertical.scene":
            name = f["name"]
            await vertical.call("switch_scene", {"scene": name})
            on_air = (await vertical.call("current_scene")).get("scene")
            if on_air != name:  # the plugin says "done" whatever happened, so ask
                return Outcome(False, f"{name} isn't a vertical scene")
            vertical.scene = on_air
            return Outcome(True, f"Vertical: {name}")
        if do == "vertical.stream.start":
            if vertical.streaming:
                return Outcome(False, "Your vertical stream is already live")
            await vertical.call("start_streaming")
            return Outcome(True, "Vertical stream starting")
        if do == "vertical.stream.stop":
            if not vertical.streaming:
                return Outcome(False, "Your vertical stream isn't live")
            await vertical.call("stop_streaming")
            return Outcome(True, "Vertical stream ending")
        if do == "vertical.record.toggle":
            was = vertical.recording
            await vertical.call("toggle_recording")
            return Outcome(True, "Vertical recording stopping" if was else "Vertical recording")
        if not vertical.backtrack:  # vertical.clip
            return Outcome(False, "The vertical replay buffer (Backtrack) is off")
        if await vertical.save_clip():
            return Outcome(True, "Vertical clip saved")
        return Outcome(False, "The vertical canvas didn't say it saved the clip")

    async def _micro(self, kind: ActionType) -> Outcome:
        """A micro control: bring its app to the front, then press its shortcut."""
        if kind.focus and not await self.laptop.focus_app(kind.focus):
            return Outcome(False, f"{kind.app} isn't open")
        await self.laptop.hotkey(kind.keys)
        return Outcome(True, kind.label.replace(" (hold)", ""))

    # Panic and Undo

    async def panic(self, steps: Iterable[Action]) -> Outcome:
        """Run every Panic step in one OBS batch, with a Cut. Remembers how to undo it.

        A step that fails doesn't stop the others: hiding most things beats hiding none.
        """
        self.stop_steps()  # a key still running its steps must not undo Panic's work
        steps = [step for step in steps if step.do in PANIC_ACTIONS]
        if not steps:
            return Outcome(False, "Panic has no steps yet. Add them in Setup.")
        if self.obs is None:
            return Outcome(False, "OBS is closed. Nothing was hidden.")
        async with self._lock:
            try:
                return await self._panic(steps)
            except ObsClosed:
                return Outcome(False, "OBS is closed. Nothing was hidden.")
            except TimeoutError:
                return Outcome(False, "OBS didn't answer. Check OBS now.")

    async def _panic(self, steps: list[Action]) -> Outcome:
        # 1. What is on now, so Undo can put it back, and which transition is the Cut.
        mute_steps = [s for s in steps if s.do in ("mute", "unmute")]
        first = await self.obs.batch(
            [("GetCurrentProgramScene", None), ("GetSceneTransitionList", None)]
            + [("GetInputMute", _input(s.fields)) for s in mute_steps],
            timeout=self.timeout,
        )
        current = _scene_name(_data(first[0]))
        cut, before = _cut_from(_data(first[1]))
        was_muted = {
            id(step): _data(result).get("inputMuted") if _succeeded(result) else None
            for step, result in zip(mute_steps, first[2:], strict=False)
        }

        # 2. The items to hide or show, in each scene they are in.
        item_scenes = sorted(
            {s.fields.get("scene") or current for s in steps if s.do in ("hide", "show")}
        )
        lists = await self.obs.batch(
            [("GetSceneItemList", {"sceneName": scene}) for scene in item_scenes],
            timeout=self.timeout,
        )
        items = {
            scene: _data(result).get("sceneItems") or [] if _succeeded(result) else []
            for scene, result in zip(item_scenes, lists, strict=False)
        }

        # 3. One batch: the Cut, then every step in order.
        problems: list[str] = []
        planned: list[tuple[Request, Request | None, str]] = []  # do, undo, name
        for step in steps:
            f = step.fields
            if step.do == "scene":
                planned.append(
                    (
                        ("SetCurrentProgramScene", _scene(f)),
                        ("SetCurrentProgramScene", {"sceneName": current}),
                        f["name"],
                    )
                )
            elif step.do in ("mute", "unmute"):
                previous = was_muted.get(id(step))
                undo = (
                    ("SetInputMute", {**_input(f), "inputMuted": previous})
                    if isinstance(previous, bool)
                    else None
                )
                request = ("SetInputMute", {**_input(f), "inputMuted": step.do == "mute"})
                planned.append((request, undo, f["source"]))
            else:
                scene = f.get("scene") or current
                item = _match_item(items.get(scene, []), f)
                if item is None:
                    problems.append(f"{f['source']} not found in {scene}")
                    continue
                target = {"sceneName": scene, "sceneItemId": item["sceneItemId"]}
                planned.append(
                    (
                        ("SetSceneItemEnabled", {**target, "sceneItemEnabled": step.do == "show"}),
                        (
                            "SetSceneItemEnabled",
                            {**target, "sceneItemEnabled": item["sceneItemEnabled"]},
                        ),
                        f["source"],
                    )
                )

        use_cut = bool(cut and cut != before and any(s.do == "scene" for s in steps))
        requests = [request for request, _, _ in planned]
        if use_cut:
            requests.insert(0, ("SetCurrentSceneTransition", {"transitionName": cut}))
        results = await self.obs.batch(requests, timeout=self.timeout) if requests else []
        step_results = results[1:] if use_cut else results

        undo: list[Request] = []
        for (_, undo_request, name), result in zip(planned, step_results, strict=False):
            if _succeeded(result):
                if undo_request is not None:
                    undo.append(undo_request)
            else:
                problems.append(_batch_problem(name, result))
        for _ in planned[len(step_results) :]:
            problems.append("OBS didn't finish every step")

        # 4. Put the streamer's own transition back, after the switch.
        if use_cut:
            await self.obs.batch(
                [("SetCurrentSceneTransition", {"transitionName": before})], timeout=self.timeout
            )

        self._undo = list(reversed(undo))
        if problems:
            return Outcome(False, "Panic: " + "; ".join(problems))
        return Outcome(True, "Hidden. Tap Undo to bring it back.")

    async def undo(self) -> Outcome:
        """Put back what the last Panic changed."""
        async with self._lock:
            if not self._undo:
                return Outcome(False, "Nothing to undo")
            if self.obs is None:
                return Outcome(False, "OBS is closed")
            try:
                results = await self.obs.batch(self._undo, timeout=self.timeout)
            except ObsClosed:
                return Outcome(False, "OBS is closed")
            except TimeoutError:
                return Outcome(False, "OBS didn't answer in time")
            self._undo = []
            if all(_succeeded(r) for r in results) and len(results) > 0:
                return Outcome(True, "Back as it was")
            return Outcome(False, "Some things couldn't be put back. Check OBS.")

    # Helpers that ask OBS

    async def _call(self, request: str, data: dict[str, Any] | None = None) -> dict[str, Any]:
        assert self.obs is not None
        return await self.obs.call(request, data, timeout=self.timeout)

    async def _current_scene(self) -> str:
        return _scene_name(await self._call("GetCurrentProgramScene"))

    async def _cut_and_current(self) -> tuple[str | None, str | None]:
        return _cut_from(await self._call("GetSceneTransitionList"))

    async def _find_item(self, scene: str, f: dict[str, str]) -> tuple[int | None, bool]:
        listing = await self._call("GetSceneItemList", {"sceneName": scene})
        item = _match_item(listing.get("sceneItems") or [], f)
        if item is None:
            return None, False
        return item["sceneItemId"], bool(item.get("sceneItemEnabled"))


# Plain helpers


OBS_MORE = frozenset(
    {
        "volume.up",
        "volume.down",
        "filter.toggle",
        "studio.toggle",
        "studio.transition",
        "virtualcam.toggle",
        "record.pause.toggle",
        "chapter.add",
    }
)


def _db_words(db: float) -> str:
    return "silent" if db <= -100 else f"{db:.0f} dB"


def _scene(f: dict[str, str]) -> dict[str, Any]:
    return {"sceneUuid": f["uuid"]} if f.get("uuid") else {"sceneName": f["name"]}


def _input(f: dict[str, str]) -> dict[str, Any]:
    return {"inputUuid": f["uuid"]} if f.get("uuid") else {"inputName": f["source"]}


def _scene_name(data: dict[str, Any]) -> str:
    return data.get("currentProgramSceneName") or data.get("sceneName") or ""


def _cut_from(data: dict[str, Any]) -> tuple[str | None, str | None]:
    """The name of OBS's Cut transition (it is translated, so find it by kind) and the
    transition in use now."""
    cut = next(
        (
            t.get("transitionName")
            for t in data.get("transitions") or []
            if t.get("transitionKind") == CUT_KIND
        ),
        None,
    )
    return cut, data.get("currentSceneTransitionName")


def _match_item(items: list[dict[str, Any]], f: dict[str, str]) -> dict[str, Any] | None:
    if f.get("uuid"):
        found = next((i for i in items if i.get("sourceUuid") == f["uuid"]), None)
        if found is not None:
            return found
    return next((i for i in items if i.get("sourceName") == f["source"]), None)


def _data(result: dict[str, Any]) -> dict[str, Any]:
    return result.get("responseData") or {}


def _succeeded(result: dict[str, Any]) -> bool:
    return bool((result.get("requestStatus") or {}).get("result"))


def _as_error(result: dict[str, Any]) -> ObsRequestError:
    status = result.get("requestStatus") or {}
    return ObsRequestError(
        result.get("requestType", "?"), status.get("code", 0), status.get("comment")
    )


def _batch_problem(name: str, result: dict[str, Any]) -> str:
    code = (result.get("requestStatus") or {}).get("code")
    if code == STATUS_RESOURCE_NOT_FOUND:
        return f"{name} not found in OBS"
    return f"OBS couldn't change {name}"


def _refusal(action: Action, error: ObsRequestError) -> str:
    """OBS's refusal, in the streamer's words."""
    do, f, code = action.do, action.fields, error.code
    if code == STATUS_RESOURCE_NOT_FOUND:
        thing = f.get("name") or f.get("source") or "That"
        return f"{thing} not found in OBS"
    if do == "stream.start" and code == STATUS_OUTPUT_RUNNING:
        return "You're already live"
    if do == "stream.stop" and code == STATUS_OUTPUT_NOT_RUNNING:
        return "You're not live"
    if do.startswith("record") and code == STATUS_OUTPUT_RUNNING:
        return "Already recording"
    if do.startswith("record") and code == STATUS_OUTPUT_NOT_RUNNING:
        return "Not recording"
    if do == "replay.save" and code == STATUS_OUTPUT_NOT_RUNNING:
        return "Replay buffer is off. Start it in OBS's Controls panel."
    return f"OBS said no: {error.comment or 'no reason given'}"


def _mute_words(source: str, muted: bool) -> str:
    name = "Mic" if "mic" in source.lower() else source
    return f"{name} muted" if muted else f"{name} on"


def _file_name(path: str) -> str:
    return ntpath.basename(path) or path
