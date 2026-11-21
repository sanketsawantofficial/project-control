"""The first deck, built from what is already in OBS, so the phone is useful at once.

Run once, when there is no settings file yet. The streamer changes it later in the app.
Scenes added to OBS later are offered on the Deck page ("Add them", hub.add_scenes).
"""

from typing import Any

from project_control.core.settings import (
    MAX_KEYS_PER_PAGE,
    MAX_LABEL,
    MAX_PAGES,
    Action,
    Key,
    Page,
    Settings,
)
from project_control.core.vertical import Vertical
from project_control.obs.client import ObsClient, ObsRequestError

# OBS's names for camera inputs on Windows, macOS and Linux.
CAMERA_KINDS = {"dshow_input", "av_capture_input", "av_capture_input_v2", "v4l2_input"}
# Scene names that usually mean "be right back", in the order we prefer them.
BRB_WORDS = ("brb", "be right back", "break", "pause", "starting", "away")
# Every scene gets a key. Up to this many share the first page with Cam; more get pages
# of their own ("Scenes", "Scenes 2"), with Cam on "Controls". Mic is always on the
# phone's bottom bar, so it gets no key; Clip is pinned to that bar.
SCENES_WITH_CONTROLS = 9
SCENES_PER_PAGE = 12


async def find_camera(obs: ObsClient) -> str:
    """The name of OBS's first camera input, or ""."""
    inputs = (await obs.call("GetInputList")).get("inputs") or []
    return next(
        (
            i["inputName"]
            for i in inputs
            if i.get("unversionedInputKind", i.get("inputKind")) in CAMERA_KINDS
        ),
        "",
    )


async def deck_from_obs(obs: ObsClient) -> Settings:
    """Scene keys from top to bottom, then Cam; Clip on the bottom bar; Panic mutes,
    hides, cuts."""
    scenes, _ = await obs.scene_list()
    special = await obs.call("GetSpecialInputs")
    mic = special.get("mic1") or ""
    camera = await find_camera(obs)
    try:
        replay = (await obs.call("GetReplayBufferStatus")) is not None
    except ObsRequestError:
        replay = False
    vertical = await Vertical.find(obs, lambda: None)  # the vertical canvas, if any
    return build_deck(
        scenes,
        mic=mic,
        camera=camera,
        replay=replay,
        vertical=vertical.scenes if vertical else None,
    )


def build_deck(
    scenes: list[str],
    *,
    mic: str,
    camera: str,
    replay: bool,
    vertical: list[str] | None = None,
) -> Settings:
    """`vertical`: the vertical canvas's scenes (Aitum Vertical plugin), or None."""
    keys: list[Key] = []
    if camera:
        keys.append(Key("Cam", Action("show.toggle", {"source": camera}), "camera"))
    bar = (Key("Clip", Action("replay.save"), "scissors"),) if replay else ()
    scene_keys = [scene_key(name) for name in scenes]
    if len(scene_keys) <= SCENES_WITH_CONTROLS:
        pages: tuple[Page, ...] = (Page("Main", tuple(scene_keys + keys)),)
    else:
        chunks = [
            scene_keys[start : start + SCENES_PER_PAGE]
            for start in range(0, len(scene_keys), SCENES_PER_PAGE)
        ]
        pages = tuple(
            Page("Scenes" if number == 1 else f"Scenes {number}", tuple(chunk))
            for number, chunk in enumerate(chunks[: MAX_PAGES - 1], start=1)
        )
        if keys:
            pages += (Page("Controls", tuple(keys)),)
    if vertical is not None:
        upright = [vertical_scene_key(name) for name in vertical[: MAX_KEYS_PER_PAGE - 2]]
        upright.append(Key("Vertical clip", Action("vertical.clip"), "scissors"))
        upright.append(Key("Vertical live", Action("vertical.stream.start"), "stream"))
        pages += (Page("Vertical", tuple(upright)),)
    panic: list[Action] = []
    if mic:
        panic.append(Action("mute", {"source": mic}))
    if camera:
        panic.append(Action("hide", {"source": camera}))
    brb = pick_brb(scenes)
    if brb:
        panic.append(Action("scene", {"name": brb, "transition": "cut"}))
    return Settings.of(pages, panic=tuple(panic), bar=bar)


def scene_key(name: str) -> Key:
    return Key(_label(name), Action("scene", {"name": name}), "scene")


def vertical_scene_key(name: str) -> Key:
    return Key(_label(name), Action("vertical.scene", {"name": name}), "vertical")


def pick_brb(scenes: list[str]) -> str:
    lowered = {name: name.lower() for name in scenes}
    for word in BRB_WORDS:
        for name, low in lowered.items():
            if word in low:
                return name
    return ""


def _label(name: Any) -> str:
    text = str(name).strip() or "Scene"
    return text if len(text) <= MAX_LABEL else text[: MAX_LABEL - 1] + "…"
