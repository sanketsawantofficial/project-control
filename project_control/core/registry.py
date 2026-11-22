"""Every kind of action a key can run, defined once.

The settings checks, the deck editor's forms, the phone's icons and the rules (which
actions only the laptop may create, which may be Panic steps) all read from here. A new
action is one entry here, one handler in actions.py and a test.

Field kinds tell the editor what to show and the settings checks what to accept:
    text    any short text            scene   an OBS scene (picked from OBS's list)
    source  an OBS source             media   one of MEDIA_KEYS
    keys    a shortcut like ctrl+m    file    a file on this laptop
    path    an app on this laptop     url     a website (http or https only)
    cut     the word "cut"            hidden  kept, but not shown in the editor
    seconds a number of seconds, from 0.1 to 30
    vscene  a scene of the vertical canvas (Aitum Vertical plugin)
    filter  a filter of the source picked above it (from OBS's list)
"""

from __future__ import annotations

from dataclasses import dataclass, field
from typing import Any

MEDIA_KEYS = ("play_pause", "next", "previous", "volume_up", "volume_down", "volume_mute")

# Packs group actions in the editor's action library, in this order.
PACKS = {
    "obs": "OBS",
    "laptop": "This laptop",
    "work": "Work",
    "meetings": "Meetings",
    "present": "Presenting",
    "gaming": "Gaming",
    "editing": "Editing",
    "vertical": "Vertical stream",
    "steps": "Steps",
}

MAX_WAIT_SECONDS = 30.0  # one wait step
VOLUME_STEP_DB = 3.0  # one tap of Volume up or down

# Windows that a key brings to the front before pressing its shortcut: a program's file
# name, optionally with words its window title must contain ("chrome.exe|Meet").
BROWSERS = ("chrome.exe", "msedge.exe", "firefox.exe", "brave.exe", "opera.exe", "vivaldi.exe")
TEAMS = ("ms-teams.exe", "teams.exe")
ZOOM = ("zoom.exe|meeting", "zoom.exe|webinar", "zoom.exe")  # the call's window first
MEET = tuple(f"{browser}|Meet" for browser in BROWSERS)
SLACK = ("slack.exe",)
SLIDES = ("powerpnt.exe",) + tuple(f"{browser}|Slides" for browser in BROWSERS)
# Editing apps, by their Windows program names
RESOLVE = ("resolve.exe",)
PREMIERE = ("adobe premiere pro.exe",)
CAPCUT = ("capcut.exe",)
PHOTOSHOP = ("photoshop.exe",)
AUDACITY = ("audacity.exe",)
EDIT_HINT = (
    "Presses {keys} in {app}: its own default shortcut. Changed your shortcuts there? "
    "Use Press a shortcut instead."
)


def _edit(id: str, label: str, icon: str, keys: str, focus: tuple[str, ...], app: str):
    """An editing app's key: its default shortcut, after bringing the app to the front."""
    return _micro(
        id,
        "editing",
        f"{app}: {label}",
        icon,
        keys,
        focus,
        app,
        hint=EDIT_HINT.format(keys=keys, app=app),
    )


@dataclass(frozen=True)
class Field:
    name: str
    kind: str
    label: str
    required: bool = True
    choices: tuple[str, ...] = ()

    def to_dict(self) -> dict[str, Any]:
        data: dict[str, Any] = {"name": self.name, "kind": self.kind, "label": self.label}
        data["required"] = self.required
        if self.choices:
            data["choices"] = list(self.choices)
        return data


@dataclass(frozen=True)
class ActionType:
    id: str  # what the settings file stores as "do"
    pack: str
    label: str  # how the editor names it
    icon: str  # one of the outline icons the pages draw
    fields: tuple[Field, ...] = field(default=())
    laptop_only: bool = False  # runs something on the laptop: a phone may never create one
    panic: bool = False  # allowed as a Panic step (always ends in the same place)
    needs_obs: bool = True  # greyed out on the phone while OBS is closed
    hint: str = ""  # one plain sentence for the editor
    # A micro control: a fixed shortcut, pressed after bringing `focus` to the front.
    keys: str = ""
    focus: tuple[str, ...] = ()
    app: str = ""  # the app's name, for "Teams isn't open"
    hold: bool = False  # the phone needs a long press (ending a stream, leaving a call)
    step_only: bool = False  # only one of several steps, never a whole key (Wait)

    def to_dict(self) -> dict[str, Any]:
        return {
            "id": self.id,
            "pack": self.pack,
            "packLabel": PACKS[self.pack],
            "label": self.label,
            "icon": self.icon,
            "fields": [f.to_dict() for f in self.fields if f.kind != "hidden"],
            "laptopOnly": self.laptop_only,
            "needsObs": self.needs_obs,
            "hint": self.hint,
            "hold": self.hold,
            "stepOnly": self.step_only,
        }


# Fields used by several actions
_UUID = Field("uuid", "hidden", "OBS's own ID", required=False)  # follows renames
_SCENE = Field("name", "scene", "Scene")
_SOURCE = Field("source", "source", "Source")
_IN_SCENE = Field("scene", "scene", "In scene (blank: the scene on air)", required=False)

_TYPES = (
    # OBS
    ActionType(
        "scene",
        "obs",
        "Switch scene",
        "scene",
        (_SCENE, _UUID, Field("transition", "cut", "Transition", required=False)),
        panic=True,
    ),
    ActionType("mute.toggle", "obs", "Mute on/off", "mic", (_SOURCE, _UUID)),
    ActionType("mute", "obs", "Mute", "mic", (_SOURCE, _UUID), panic=True),
    ActionType("unmute", "obs", "Unmute", "mic", (_SOURCE, _UUID), panic=True),
    ActionType("show.toggle", "obs", "Show/hide a source", "eye", (_SOURCE, _UUID, _IN_SCENE)),
    ActionType("hide", "obs", "Hide a source", "eye", (_SOURCE, _UUID, _IN_SCENE), panic=True),
    ActionType("show", "obs", "Show a source", "eye", (_SOURCE, _UUID, _IN_SCENE), panic=True),
    ActionType(
        "replay.save", "obs", "Save a clip", "scissors", hint="Needs the replay buffer on in OBS."
    ),
    ActionType("record.toggle", "obs", "Recording on/off", "record"),
    ActionType("record.start", "obs", "Start recording", "record"),
    ActionType("record.stop", "obs", "Stop recording", "record"),
    ActionType("stream.start", "obs", "Go live", "stream"),
    ActionType(
        "stream.stop",
        "obs",
        "End stream (hold)",
        "stream",
        hint="On the phone this key needs a long press, so one tap can never end your stream.",
        hold=True,
    ),
    # OBS, more
    ActionType(
        "volume.up",
        "obs",
        "Volume up",
        "volumeUp",
        (_SOURCE, _UUID),
        hint=f"Turns a sound in OBS up by {VOLUME_STEP_DB:g} dB, never above 0 dB.",
    ),
    ActionType(
        "volume.down",
        "obs",
        "Volume down",
        "volumeDown",
        (_SOURCE, _UUID),
        hint=f"Turns a sound in OBS down by {VOLUME_STEP_DB:g} dB.",
    ),
    ActionType(
        "filter.toggle",
        "obs",
        "Filter on/off",
        "filter",
        (_SOURCE, Field("filter", "filter", "Filter")),
        hint="Turns one of a source's filters on or off: a noise filter, a colour look.",
    ),
    ActionType("studio.toggle", "obs", "Studio Mode on/off", "studio"),
    ActionType(
        "studio.transition",
        "obs",
        "Studio Mode: transition",
        "next",
        hint="Sends the scene in Preview to Program, as OBS's Transition button does.",
    ),
    ActionType("virtualcam.toggle", "obs", "Virtual camera on/off", "camera"),
    ActionType("record.pause.toggle", "obs", "Pause recording on/off", "record"),
    ActionType(
        "chapter.add",
        "obs",
        "Mark this moment",
        "flag",
        hint="Adds a chapter mark to the recording, for finding the moment later. "
        "Needs OBS 30.2 or newer, recording as Hybrid MP4.",
    ),
    # This laptop
    ActionType(
        "sound",
        "laptop",
        "Play a sound",
        "sound",
        (Field("file", "file", "Sound file on this laptop"),),
        needs_obs=False,
        hint="Plays on this laptop. Your sound files stay on this laptop.",
    ),
    ActionType(
        "media",
        "laptop",
        "Music control",
        "music",
        (Field("key", "media", "Music key", choices=MEDIA_KEYS),),
        needs_obs=False,
    ),
    ActionType(
        "hotkey",
        "laptop",
        "Press a shortcut",
        "keyboard",
        (Field("keys", "keys", "Shortcut, like ctrl+shift+m"),),
        laptop_only=True,
        needs_obs=False,
        hint="Pressed on this laptop. Only this laptop can set these keys.",
    ),
    ActionType(
        "app",
        "laptop",
        "Open an app",
        "app",
        (Field("path", "path", "App on this laptop"),),
        laptop_only=True,
        needs_obs=False,
        hint="Only this laptop can set keys that open apps. A phone never can.",
    ),
    ActionType(
        "website",
        "laptop",
        "Open a website",
        "globe",
        (Field("url", "url", "Website address"),),
        laptop_only=True,
        needs_obs=False,
    ),
    ActionType(
        "text",
        "laptop",
        "Type a text snippet",
        "text",
        (Field("text", "text", "Text to type"),),
        laptop_only=True,
        needs_obs=False,
        hint="Typed into whatever is in front on this laptop: a chat, an email, a form.",
    ),
    ActionType(
        "folder",
        "laptop",
        "Open a folder",
        "folder",
        (Field("path", "path", "Folder on this laptop"),),
        laptop_only=True,
        needs_obs=False,
    ),
    ActionType(
        "file",
        "laptop",
        "Open a file",
        "file",
        (Field("path", "path", "File on this laptop"),),
        laptop_only=True,
        needs_obs=False,
    ),
    ActionType("lock", "laptop", "Lock this laptop", "lock", laptop_only=True, needs_obs=False),
    ActionType(
        "mic.all.toggle",
        "laptop",
        "Mic everywhere on/off",
        "micOff",
        needs_obs=False,
        hint="Windows' own mute: calls, games and OBS all stop hearing the mic. Windows only.",
    ),
    ActionType(
        "mic.all.mute",
        "laptop",
        "Mute the mic everywhere",
        "micOff",
        needs_obs=False,
        hint="Windows' own mute: calls, games and OBS all stop hearing the mic. Windows only.",
    ),
    ActionType(
        "mic.all.unmute",
        "laptop",
        "Unmute the mic everywhere",
        "mic",
        needs_obs=False,
        hint="Turns Windows' own microphone mute off again.",
    ),
)


DISCORD_HINT = (
    "Presses {keys}. If Discord doesn't react while you play, add {keys} as "
    "{what} in Discord: Settings › Keybinds."
)


def _micro(
    id: str,
    pack: str,
    label: str,
    icon: str,
    keys: str,
    focus: tuple[str, ...] = (),
    app: str = "",
    hold: bool = False,
    hint: str = "",
) -> ActionType:
    """A micro control: one fixed shortcut, in the right app."""
    return ActionType(
        id,
        pack,
        label,
        icon,
        laptop_only=True,
        needs_obs=False,
        keys=keys,
        focus=focus,
        app=app,
        hold=hold,
        hint=hint or f"Presses {keys}" + (f" in {app}." if app else "."),
    )


# Each app's own keyboard shortcuts: no account, nothing read from the app.
_MICRO = (
    # Work: everyday editing and Windows
    _micro("work.copy", "work", "Copy", "copy", "ctrl+c"),
    _micro("work.paste", "work", "Paste", "paste", "ctrl+v"),
    _micro("work.cut", "work", "Cut", "scissors", "ctrl+x"),
    _micro("work.undo", "work", "Undo", "undo", "ctrl+z"),
    _micro("work.redo", "work", "Redo", "redo", "ctrl+y"),
    _micro("work.select_all", "work", "Select all", "text", "ctrl+a"),
    _micro("work.save", "work", "Save", "save", "ctrl+s"),
    _micro("work.find", "work", "Find", "search", "ctrl+f"),
    _micro("work.new_tab", "work", "New tab", "tab", "ctrl+t"),
    _micro("work.close_tab", "work", "Close tab", "tab", "ctrl+w"),
    _micro("work.reopen_tab", "work", "Reopen closed tab", "tab", "ctrl+shift+t"),
    _micro("work.switch_app", "work", "Switch app", "switch", "alt+tab"),
    _micro("work.task_view", "work", "All windows", "window", "win+tab"),
    _micro("work.show_desktop", "work", "Show desktop", "window", "win+d"),
    _micro("work.screenshot", "work", "Screenshot", "screenshot", "win+shift+s"),
    _micro("work.clipboard", "work", "Clipboard history", "paste", "win+v"),
    _micro("work.emoji", "work", "Emoji", "emoji", "win+period"),
    _micro("work.explorer", "work", "File Explorer", "folder", "win+e"),
    # Work chat: Slack
    _micro("slack.jump", "work", "Slack: jump to", "search", "ctrl+k", SLACK, "Slack"),
    _micro("slack.unreads", "work", "Slack: all unreads", "chat", "ctrl+shift+a", SLACK, "Slack"),
    _micro("slack.status", "work", "Slack: set status", "chat", "ctrl+shift+y", SLACK, "Slack"),
    _micro("slack.huddle", "work", "Slack: huddle", "headphones", "ctrl+shift+h", SLACK, "Slack"),
    # Meetings: Microsoft Teams
    _micro("teams.mute", "meetings", "Teams: mute on/off", "mic", "ctrl+shift+m", TEAMS, "Teams"),
    _micro(
        "teams.camera", "meetings", "Teams: camera on/off", "camera", "ctrl+shift+o", TEAMS, "Teams"
    ),
    _micro("teams.hand", "meetings", "Teams: raise hand", "hand", "ctrl+shift+k", TEAMS, "Teams"),
    _micro(
        "teams.share", "meetings", "Teams: share screen", "share", "ctrl+shift+e", TEAMS, "Teams"
    ),
    _micro(
        "teams.leave",
        "meetings",
        "Teams: leave (hold)",
        "leave",
        "ctrl+shift+h",
        TEAMS,
        "Teams",
        hold=True,
    ),
    # Meetings: Zoom
    _micro("zoom.mute", "meetings", "Zoom: mute on/off", "mic", "alt+a", ZOOM, "Zoom"),
    _micro("zoom.camera", "meetings", "Zoom: camera on/off", "camera", "alt+v", ZOOM, "Zoom"),
    _micro("zoom.hand", "meetings", "Zoom: raise hand", "hand", "alt+y", ZOOM, "Zoom"),
    _micro("zoom.share", "meetings", "Zoom: share screen", "share", "alt+s", ZOOM, "Zoom"),
    _micro("zoom.chat", "meetings", "Zoom: chat", "chat", "alt+h", ZOOM, "Zoom"),
    _micro(
        "zoom.leave",
        "meetings",
        "Zoom: end or leave (hold)",
        "leave",
        "alt+q",
        ZOOM,
        "Zoom",
        hold=True,
    ),
    # Meetings: Google Meet, in the browser
    _micro("meet.mute", "meetings", "Meet: mute on/off", "mic", "ctrl+d", MEET, "Google Meet"),
    _micro(
        "meet.camera", "meetings", "Meet: camera on/off", "camera", "ctrl+e", MEET, "Google Meet"
    ),
    _micro("meet.hand", "meetings", "Meet: raise hand", "hand", "ctrl+alt+h", MEET, "Google Meet"),
    _micro("meet.chat", "meetings", "Meet: chat", "chat", "ctrl+alt+c", MEET, "Google Meet"),
    # Editing apps: their default shortcuts (module 23)
    _edit("resolve.play", "play/stop", "music", "space", RESOLVE, "DaVinci Resolve"),
    _edit("resolve.split", "split clip", "scissors", "ctrl+b", RESOLVE, "DaVinci Resolve"),
    _edit("resolve.in", "mark in", "previous", "i", RESOLVE, "DaVinci Resolve"),
    _edit("resolve.out", "mark out", "next", "o", RESOLVE, "DaVinci Resolve"),
    _edit("resolve.marker", "add marker", "flag", "m", RESOLVE, "DaVinci Resolve"),
    _edit("resolve.undo", "undo", "undo", "ctrl+z", RESOLVE, "DaVinci Resolve"),
    _edit("resolve.save", "save project", "save", "ctrl+s", RESOLVE, "DaVinci Resolve"),
    _edit("resolve.redo", "redo", "redo", "ctrl+shift+z", RESOLVE, "DaVinci Resolve"),
    _edit("resolve.blade", "blade tool", "scissors", "b", RESOLVE, "DaVinci Resolve"),
    _edit("resolve.select", "selection tool", "switch", "a", RESOLVE, "DaVinci Resolve"),
    _edit("resolve.snap", "snapping on/off", "grid", "n", RESOLVE, "DaVinci Resolve"),
    _edit("resolve.fit", "zoom to fit", "window", "shift+z", RESOLVE, "DaVinci Resolve"),
    _edit("resolve.cinema", "full-screen viewer", "present", "p", RESOLVE, "DaVinci Resolve"),
    _edit("resolve.start", "go to start", "previous", "home", RESOLVE, "DaVinci Resolve"),
    _edit("premiere.play", "play/stop", "music", "space", PREMIERE, "Premiere Pro"),
    _edit("premiere.cut", "add edit", "scissors", "ctrl+k", PREMIERE, "Premiere Pro"),
    _edit("premiere.trim_before", "ripple trim before", "previous", "q", PREMIERE, "Premiere Pro"),
    _edit("premiere.trim_after", "ripple trim after", "next", "w", PREMIERE, "Premiere Pro"),
    _edit("premiere.marker", "add marker", "flag", "m", PREMIERE, "Premiere Pro"),
    _edit("premiere.undo", "undo", "undo", "ctrl+z", PREMIERE, "Premiere Pro"),
    _edit("premiere.export", "export", "share", "ctrl+m", PREMIERE, "Premiere Pro"),
    _edit("premiere.redo", "redo", "redo", "ctrl+shift+z", PREMIERE, "Premiere Pro"),
    _edit("premiere.razor", "razor tool", "scissors", "c", PREMIERE, "Premiere Pro"),
    _edit("premiere.select", "selection tool", "switch", "v", PREMIERE, "Premiere Pro"),
    _edit("premiere.ripple", "ripple delete", "leave", "shift+delete", PREMIERE, "Premiere Pro"),
    _edit("premiere.snap", "snapping on/off", "grid", "s", PREMIERE, "Premiere Pro"),
    _edit("premiere.fit", "zoom to sequence", "window", "backslash", PREMIERE, "Premiere Pro"),
    _edit("premiere.render", "render in to out", "record", "enter", PREMIERE, "Premiere Pro"),
    _edit("capcut.play", "play/pause", "music", "space", CAPCUT, "CapCut"),
    _edit("capcut.split", "split", "scissors", "ctrl+b", CAPCUT, "CapCut"),
    _edit("capcut.undo", "undo", "undo", "ctrl+z", CAPCUT, "CapCut"),
    _edit("capcut.redo", "redo", "redo", "ctrl+shift+z", CAPCUT, "CapCut"),
    _edit("capcut.marker", "add marker", "flag", "m", CAPCUT, "CapCut"),
    _edit("capcut.delete", "delete clip", "leave", "delete", CAPCUT, "CapCut"),
    _edit("capcut.export", "export", "share", "ctrl+e", CAPCUT, "CapCut"),
    _edit("photoshop.undo", "undo", "undo", "ctrl+z", PHOTOSHOP, "Photoshop"),
    _edit("photoshop.redo", "redo", "redo", "ctrl+shift+z", PHOTOSHOP, "Photoshop"),
    _edit("photoshop.brush", "brush", "text", "b", PHOTOSHOP, "Photoshop"),
    _edit("photoshop.move", "move", "switch", "v", PHOTOSHOP, "Photoshop"),
    _edit("photoshop.duplicate", "duplicate layer", "copy", "ctrl+j", PHOTOSHOP, "Photoshop"),
    _edit("photoshop.fit", "fit on screen", "window", "ctrl+0", PHOTOSHOP, "Photoshop"),
    _edit("photoshop.save", "save", "save", "ctrl+s", PHOTOSHOP, "Photoshop"),
    _edit("photoshop.eraser", "eraser", "text", "e", PHOTOSHOP, "Photoshop"),
    _edit("photoshop.crop", "crop", "scissors", "c", PHOTOSHOP, "Photoshop"),
    _edit("photoshop.transform", "free transform", "window", "ctrl+t", PHOTOSHOP, "Photoshop"),
    _edit("photoshop.layer", "new layer", "copy", "ctrl+shift+n", PHOTOSHOP, "Photoshop"),
    _edit("photoshop.deselect", "deselect", "blank", "ctrl+d", PHOTOSHOP, "Photoshop"),
    _edit("photoshop.save_as", "save as", "save", "ctrl+shift+s", PHOTOSHOP, "Photoshop"),
    _edit("audacity.record", "record", "record", "r", AUDACITY, "Audacity"),
    _edit("audacity.play", "play/stop", "music", "space", AUDACITY, "Audacity"),
    _edit("audacity.split", "split", "scissors", "ctrl+i", AUDACITY, "Audacity"),
    _edit("audacity.undo", "undo", "undo", "ctrl+z", AUDACITY, "Audacity"),
    _edit("audacity.redo", "redo", "redo", "ctrl+y", AUDACITY, "Audacity"),
    _edit("audacity.export", "export audio", "share", "ctrl+shift+e", AUDACITY, "Audacity"),
    # Presenting: PowerPoint, or Google Slides in the browser
    _micro(
        "present.start", "present", "Start the slideshow", "present", "f5", SLIDES, "your slides"
    ),
    _micro(
        "present.from_here",
        "present",
        "Start from this slide",
        "present",
        "shift+f5",
        SLIDES,
        "your slides",
    ),
    _micro("present.next", "present", "Next slide", "next", "right", SLIDES, "your slides"),
    _micro(
        "present.previous", "present", "Previous slide", "previous", "left", SLIDES, "your slides"
    ),
    _micro("present.black", "present", "Black screen on/off", "blank", "b", SLIDES, "your slides"),
    _micro("present.end", "present", "End the slideshow", "leave", "esc", SLIDES, "your slides"),
    # Gaming: no window is brought to the front, so the game keeps focus. Discord hears
    # these from any window once they're in its Settings › Keybinds.
    _micro(
        "discord.mute",
        "gaming",
        "Discord: mute on/off",
        "mic",
        "ctrl+shift+m",
        hint=DISCORD_HINT.format(keys="Ctrl+Shift+M", what="Toggle Mute"),
    ),
    _micro(
        "discord.deafen",
        "gaming",
        "Discord: deafen on/off",
        "headphones",
        "ctrl+shift+d",
        hint=DISCORD_HINT.format(keys="Ctrl+Shift+D", what="Toggle Deafen"),
    ),
)

# Vertical streams through the Aitum Vertical plugin (core/vertical.py)
_VERTICAL_HINT = "Needs the Aitum Vertical plugin in OBS."
_VERTICAL = (
    ActionType(
        "vertical.scene",
        "vertical",
        "Vertical: switch scene",
        "vertical",
        (Field("name", "vscene", "Vertical scene"),),
        hint="Switches the vertical canvas's scene. " + _VERTICAL_HINT,
    ),
    ActionType(
        "vertical.stream.start",
        "vertical",
        "Vertical: go live",
        "stream",
        hint="Starts the vertical stream, after the check before going live. " + _VERTICAL_HINT,
    ),
    ActionType(
        "vertical.stream.stop",
        "vertical",
        "Vertical: end stream (hold)",
        "stream",
        hold=True,
        hint="Ends the vertical stream; the phone needs a long press. " + _VERTICAL_HINT,
    ),
    ActionType(
        "vertical.record.toggle",
        "vertical",
        "Vertical: record on/off",
        "record",
        hint="Starts or stops recording the vertical canvas. " + _VERTICAL_HINT,
    ),
    ActionType(
        "vertical.clip",
        "vertical",
        "Vertical: save a clip",
        "scissors",
        hint="Saves the vertical replay buffer (Backtrack). " + _VERTICAL_HINT,
    ),
)

_STEPS = (
    ActionType(
        "wait",
        "steps",
        "Wait",
        "clock",
        (Field("seconds", "seconds", "Seconds"),),
        needs_obs=False,
        step_only=True,
        hint="Waits before the next step: time for a scene to settle or an app to open.",
    ),
)

_TYPES = _TYPES + _VERTICAL + _MICRO + _STEPS

REGISTRY: dict[str, ActionType] = {t.id: t for t in _TYPES}

LAPTOP_ONLY = frozenset(t.id for t in _TYPES if t.laptop_only)
PANIC_ACTIONS = frozenset(t.id for t in _TYPES if t.panic)
OFFLINE_ACTIONS = frozenset(t.id for t in _TYPES if not t.needs_obs)


def action_types() -> list[dict[str, Any]]:
    """The registry as the editor and the phone read it."""
    return [t.to_dict() for t in _TYPES]
