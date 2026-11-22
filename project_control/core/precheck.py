"""The check before going live (module 14): what would embarrass you on stream.

It reads only what the app already follows (core/live.py): nothing new is asked of OBS,
so it's instant. A problem names itself in plain words, and where the laptop can put it
right in one tap, says how ("Unmute"). Going live anyway is always the person's call.
"""

from __future__ import annotations

from dataclasses import dataclass
from typing import Any

from project_control.core.live import Live
from project_control.core.settings import Settings, leaf_keys

QUIET_SECONDS = 30  # no sound from the mic for this long, while unmuted, is worth a word


@dataclass(frozen=True)
class Check:
    id: str
    ok: bool
    words: str
    fix: str = ""  # what the laptop can do about it: "unmute", "replay", "micguard"
    fix_words: str = ""  # the button: "Unmute"

    def to_dict(self) -> dict[str, Any]:
        data: dict[str, Any] = {"id": self.id, "ok": self.ok, "words": self.words}
        if self.fix:
            data["fix"] = self.fix
            data["fixWords"] = self.fix_words
        return data


def before_live(
    live: Live | None, settings: Settings, practice: bool, *, vertical: bool = False
) -> list[Check]:
    """Every check, passed or not, in the order the person reads them. `vertical`: for
    the vertical stream (it shares the mic and Mic Guard with the main one)."""
    if live is None:
        return [Check("obs", False, "OBS is closed.")]
    on_air = live.vertical.streaming if vertical and live.vertical else live.stream != "off"
    if on_air:
        return [Check("live", True, "You're live.")]  # nothing to hold back
    checks = [
        Check("practice", True, "Your real OBS, not practice mode.")
        if not practice
        else Check("practice", False, "This is practice mode: the stand-in OBS, not your real one.")
    ]
    if live.mic is None:
        checks.append(Check("mic", False, "OBS has no mic set up, so nobody would hear you."))
    elif live.mic_muted:
        checks.append(Check("mic", False, "Your mic is muted.", "unmute", "Unmute"))
    else:
        checks.append(Check("mic", True, "Your mic is on."))
        quiet = live.seconds_since_sound()
        if quiet >= QUIET_SECONDS:
            checks.append(
                Check(
                    "sound",
                    False,
                    f"No sound from your mic for {int(quiet)} seconds. Is it plugged in?",
                )
            )
    breaks = [step.fields.get("name") for step in settings.panic if step.do == "scene"]
    if live.scene and live.scene in breaks:
        checks.append(Check("scene", False, f"Your break scene, {live.scene}, is on air."))
    elif live.scene:
        checks.append(Check("scene", True, f"Showing: {live.scene}."))
    clips = any(
        step.do == "replay.save"
        for key in leaf_keys(settings.profile.every_page)
        for step in key.steps
    )
    if clips and live.replay is False:
        checks.append(
            Check(
                "replay",
                False,
                "The replay buffer is off, so Clip won't save.",
                "replay",
                "Start it",
            )
        )
    elif clips and live.replay is None:
        checks.append(
            Check(
                "replay",
                False,
                "The replay buffer isn't set up in OBS, so Clip won't save. "
                "In OBS: Settings › Output › Replay Buffer.",
            )
        )
    elif clips:
        checks.append(Check("replay", True, "The replay buffer is on: Clip will save."))
    if settings.mic_guard.on:
        checks.append(Check("micguard", True, "Mic Guard is on."))
    else:
        checks.append(Check("micguard", False, "Mic Guard is off.", "micguard", "Turn on"))
    return checks


def problems(checks: list[Check]) -> list[Check]:
    return [check for check in checks if not check.ok]
