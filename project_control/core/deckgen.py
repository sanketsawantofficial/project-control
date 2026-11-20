"""The first deck, built from what is already in OBS, so the phone is useful at once.

Run once, when there is no settings file yet. The streamer changes it later in Setup.
"""

from typing import Any

from project_control.core.settings import MAX_KEYS_PER_PAGE, MAX_LABEL, Action, Key, Page, Settings
from project_control.obs.client import ObsClient, ObsRequestError

# OBS's names for camera inputs on Windows, macOS and Linux.
CAMERA_KINDS = {"dshow_input", "av_capture_input", "av_capture_input_v2", "v4l2_input"}
# Scene names that usually mean "be right back", in the order we prefer them.
BRB_WORDS = ("brb", "be right back", "break", "pause", "starting", "away")
MAX_SCENE_KEYS = 8


async def deck_from_obs(obs: ObsClient) -> Settings:
    """Scene keys from top to bottom, then Mic, Cam and Clip; Panic mutes, hides, cuts."""
    scenes, _ = await obs.scene_list()
    special = await obs.call("GetSpecialInputs")
    mic = special.get("mic1") or ""
    inputs = (await obs.call("GetInputList")).get("inputs") or []
    camera = next(
        (
            i["inputName"]
            for i in inputs
            if i.get("unversionedInputKind", i.get("inputKind")) in CAMERA_KINDS
        ),
        "",
    )
    try:
        replay = (await obs.call("GetReplayBufferStatus")) is not None
    except ObsRequestError:
        replay = False
    return build_deck(scenes, mic=mic, camera=camera, replay=replay)


def build_deck(scenes: list[str], *, mic: str, camera: str, replay: bool) -> Settings:
    keys: list[Key] = []
    if mic:
        keys.append(Key("Mic", Action("mute.toggle", {"source": mic}), "mic"))
    if camera:
        keys.append(Key("Cam", Action("show.toggle", {"source": camera}), "camera"))
    if replay:
        keys.append(Key("Clip", Action("replay.save"), "scissors"))
    room = min(MAX_SCENE_KEYS, MAX_KEYS_PER_PAGE - len(keys))
    scene_keys = [
        Key(_label(name), Action("scene", {"name": name}), "scene") for name in scenes[:room]
    ]
    panic: list[Action] = []
    if mic:
        panic.append(Action("mute", {"source": mic}))
    if camera:
        panic.append(Action("hide", {"source": camera}))
    brb = pick_brb(scenes)
    if brb:
        panic.append(Action("scene", {"name": brb, "transition": "cut"}))
    return Settings(pages=(Page("Main", tuple(scene_keys + keys)),), panic=tuple(panic))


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
