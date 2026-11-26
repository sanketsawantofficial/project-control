"""The settings file: profiles of pages of keys, the Panic steps and Mic Guard's timings.

One JSON file the streamer can back up. It holds no secrets: paired phones live in
their own file (pairing.py). Every value is checked when the file is read, so the rest
of the app never meets a half-made key. Saving swaps in a whole new file.

The shape is in docs/architecture.md, "Settings file".
"""

import json
import math
import re
import time
from collections.abc import Iterable, Iterator
from dataclasses import dataclass, field, replace
from pathlib import Path
from typing import Any

from project_control.core.registry import (
    LAPTOP_ONLY,
    MAX_WAIT_SECONDS,
    MEDIA_KEYS,
    PANIC_ACTIONS,
    REGISTRY,
)
from project_control.utils.files import write_whole_file

__all__ = ["LAPTOP_ONLY", "MEDIA_KEYS", "PANIC_ACTIONS"]

VERSION = 2  # 2: profiles of pages. Version 1 (one list of pages) converts by itself.
MAX_LABEL = 40
MAX_PAGES = 50
MAX_KEYS_PER_PAGE = 48
MAX_PROFILES = 20
MAX_STEPS = 12  # in one key
MAX_FOLDER_PAGES = 10  # in one folder
MAX_BAR_KEYS = 2  # pinned beside Mic, Undo and Panic on the phone's bottom bar
# A key's own colour: decoration only, so never green, red or yellow (on, muted, warning).
KEY_COLORS = ("purple", "indigo", "teal", "orange", "pink", "sand")
ME_COLORS = ("blue", "green", "purple", "orange", "pink", "teal")  # the person's avatar
ME_ICONS = ("mic", "headphones", "camera", "music", "scene", "hand")  # or their initial
MAX_WAIT_TOTAL = 60.0  # seconds of waiting in one key
DEFAULT_PROFILE = "Streaming"


class SettingsError(ValueError):
    """The file can't be used. `problems` lists each one, saying where it is."""

    def __init__(self, problems: list[str]):
        super().__init__("; ".join(problems))
        self.problems = problems


class SettingsTooNew(SettingsError):
    """Written by a newer version of the app. We leave it untouched."""


@dataclass(frozen=True)
class Action:
    do: str
    fields: dict[str, str] = field(default_factory=dict)

    def to_dict(self) -> dict[str, Any]:
        return {"do": self.do, **self.fields}

    @property
    def laptop_only(self) -> bool:
        return self.do in LAPTOP_ONLY


# What a folder key does: it opens, on the phone itself. Nothing is sent or run.
FOLDER_OPEN = Action("folder.open")


@dataclass(frozen=True)
class Key:
    """One key. Usually one action; a key with several steps runs `action`, then each of
    `then` in order (the settings file lists them all under "steps"). A folder key holds
    pages of its own keys instead (one level: never a folder inside a folder)."""

    label: str
    action: Action
    icon: str = ""
    then: tuple[Action, ...] = ()
    folder: tuple["Page", ...] = ()
    color: str = ""  # one of KEY_COLORS, or "" for none
    # A two-way key: the next tap runs this instead, then the first again, and so on.
    second: "Key | None" = None
    # Kept in the deck but not shown on the phone (owner, 23 November 2026)
    hidden: bool = False

    @classmethod
    def folder_of(
        cls, label: str, pages: tuple["Page", ...], icon: str = "", color: str = ""
    ) -> "Key":
        return cls(label, FOLDER_OPEN, icon, folder=pages, color=color)

    @property
    def is_folder(self) -> bool:
        return bool(self.folder)

    @property
    def steps(self) -> tuple[Action, ...]:
        """What the key runs, in order. A folder runs nothing."""
        return () if self.folder else (self.action, *self.then)

    @property
    def multi(self) -> bool:
        return bool(self.then)

    def to_dict(self) -> dict[str, Any]:
        data: dict[str, Any] = {"label": self.label}
        if self.icon:
            data["icon"] = self.icon
        if self.color:
            data["color"] = self.color
        if self.hidden:
            data["hidden"] = True
        if self.folder:
            data["folder"] = [page.to_dict() for page in self.folder]
        elif self.multi:
            data["steps"] = [step.to_dict() for step in self.steps]
        else:
            data["action"] = self.action.to_dict()
        if self.second is not None:
            data["second"] = self.second.to_dict()
        return data


@dataclass(frozen=True)
class Page:
    name: str
    keys: tuple[Key, ...] = ()

    def to_dict(self) -> dict[str, Any]:
        return {"name": self.name, "keys": [key.to_dict() for key in self.keys]}


def leaf_keys(pages: Iterable[Page]) -> Iterator[Key]:
    """Every key that runs something, the keys inside folders included."""
    for page in pages:
        for key in page.keys:
            if key.folder:
                yield from leaf_keys(key.folder)
            else:
                yield key
                if key.second is not None:  # a two-way key's other job counts too
                    yield key.second


@dataclass(frozen=True)
class MicGuardSettings:
    talk_seconds: float = 3.0
    silent_minutes: float = 2.0
    source: str = ""  # the mic input in OBS; empty means OBS's own "Mic/Auxiliary Audio"
    # The level that counts as talking, from the first-run check. Until then a starting
    # guess; stage 1's test 3 measures the real one (spikes/RESULTS.md).
    threshold_db: float = -40.0
    on: bool = True


MAX_SWITCH_APPS = 20  # programs that bring one deck to the phone


DAY_NAMES = ("mon", "tue", "wed", "thu", "fri", "sat", "sun")


@dataclass(frozen=True)
class Hours:
    """When a deck comes onto the phone by itself: these days, from one time to another
    (on this laptop's clock). "to" earlier than "from" runs past midnight."""

    days: tuple[int, ...]  # 0 is Monday
    start: str  # "09:00"
    end: str  # "17:30"

    def covers(self, weekday: int, minute: int) -> bool:
        """Whether a moment (weekday 0-6, minutes since midnight) is inside these hours."""
        start, end = _minutes(self.start), _minutes(self.end)
        if start <= end:
            return weekday in self.days and start <= minute < end
        # past midnight: the evening of a listed day, or the small hours after it
        return (weekday in self.days and minute >= start) or (
            (weekday - 1) % 7 in self.days and minute < end
        )

    def to_dict(self) -> dict[str, Any]:
        return {"days": [DAY_NAMES[day] for day in self.days], "from": self.start, "to": self.end}


def _minutes(clock: str) -> int:
    hours, minutes = clock.split(":")
    return int(hours) * 60 + int(minutes)


@dataclass(frozen=True)
class Profile:
    """A whole deck for one purpose: Streaming, Meetings, Editing...

    It can switch onto the phone by itself (core/autoswitch.py): when one of `apps`
    (program file names, like "ms-teams.exe") comes to the front of the laptop, or, with
    `on_live`, while the stream is live. Both are off unless the person turns them on."""

    name: str
    pages: tuple[Page, ...] = (Page("Main"),)
    apps: tuple[str, ...] = ()
    on_live: bool = False
    hours: Hours | None = None  # working hours: the deck comes up by itself
    # Up to two keys pinned to the phone's bottom bar, beside Mic, Undo and Panic.
    bar: tuple[Key, ...] = ()
    # The bottom bar on this deck: True shown, False hidden, None decided by the deck
    # (shown for decks with OBS keys or pinned keys).
    show_bar: bool | None = None
    # Where the phone's Sounds and Chat pages sit among this deck's pages: "page" stands
    # for the deck's next page, in order (owner, 22 November 2026). Empty: the deck's
    # pages, then Sounds, then Chat. `hide_tabs` lists the ones this deck doesn't show.
    tab_order: tuple[str, ...] = ()
    hide_tabs: tuple[str, ...] = ()

    @property
    def every_page(self) -> tuple[Page, ...]:
        """The deck's pages and, as one more page, its pinned bar keys: for anything that
        must see every key the deck can press."""
        return self.pages + ((Page("Bottom bar", self.bar),) if self.bar else ())

    def to_dict(self) -> dict[str, Any]:
        data: dict[str, Any] = {"name": self.name}
        if self.apps or self.on_live or self.hours:
            data["switchWhen"] = {"apps": list(self.apps), "live": self.on_live}
            if self.hours:
                data["switchWhen"]["hours"] = self.hours.to_dict()
        data["pages"] = [page.to_dict() for page in self.pages]
        if self.bar:
            data["bar"] = [key.to_dict() for key in self.bar]
        if self.show_bar is not None:
            data["showBar"] = self.show_bar
        if self.tab_order:
            data["tabOrder"] = list(self.tab_order)
        if self.hide_tabs:
            data["hideTabs"] = list(self.hide_tabs)
        return data


@dataclass(frozen=True)
class Settings:
    profiles: tuple[Profile, ...] = (Profile(DEFAULT_PROFILE),)
    panic: tuple[Action, ...] = ()  # one Panic for every profile: safety doesn't change
    mic_guard: MicGuardSettings = MicGuardSettings()
    active: int = 0  # which profile the phone shows
    welcomed: bool = False  # the "What will you use it for?" question was answered
    use_obs: bool = True  # off: a control deck for work only; the app never looks for OBS
    chat_twitch: str = ""  # a Twitch channel whose chat the phone shows (no account needed)
    chat_youtube: str = ""  # a YouTube channel or stream link: the phone opens its chat page
    me_name: str = ""  # the person's own name: "Good evening, Sanket", their initial on the phone
    me_color: str = ""  # their avatar's colour, one of ME_COLORS
    sounds_on_laptop: bool = False  # the sound board plays on the speakers, not into OBS
    check_updates: bool = False  # Settings › Updates: ask the website for a newer version
    chat_kick: str = ""  # a Kick channel whose chat the phone shows (no account needed)
    me_icon: str = ""  # their avatar: one of ME_ICONS, or "" for their initial

    @classmethod
    def of(
        cls,
        pages: tuple[Page, ...],
        panic: tuple[Action, ...] = (),
        mic_guard: MicGuardSettings = MicGuardSettings(),
        bar: tuple[Key, ...] = (),
    ) -> "Settings":
        """One profile with these pages: the shape of a first deck."""
        return cls((Profile(DEFAULT_PROFILE, pages, bar=bar),), panic, mic_guard)

    @property
    def profile(self) -> Profile:
        return self.profiles[self.active]

    @property
    def pages(self) -> tuple[Page, ...]:
        """The pages of the profile in use. Most of the app only needs these."""
        return self.profile.pages

    def all_pages(self) -> tuple[Page, ...]:
        """Every page of every deck, pinned bar keys included."""
        return tuple(page for profile in self.profiles for page in profile.every_page)

    def with_pages(self, pages: tuple[Page, ...]) -> "Settings":
        """The same settings with the profile in use holding these pages."""
        profiles = list(self.profiles)
        profiles[self.active] = replace(self.profile, pages=pages)
        return replace(self, profiles=tuple(profiles))

    def to_dict(self) -> dict[str, Any]:
        return {
            "version": VERSION,
            "activeProfile": self.profile.name,
            "welcomed": self.welcomed,
            **({} if self.use_obs else {"useObs": False}),  # written only when turned off
            **(
                {
                    "me": {
                        "name": self.me_name,
                        "color": self.me_color,
                        **({"icon": self.me_icon} if self.me_icon else {}),
                    }
                }
                if self.me_name
                else {}
            ),
            **({"soundsOnLaptop": True} if self.sounds_on_laptop else {}),
            **({"checkUpdates": True} if self.check_updates else {}),
            **(
                {
                    "chat": {
                        "twitch": self.chat_twitch,
                        "youtube": self.chat_youtube,
                        **({"kick": self.chat_kick} if self.chat_kick else {}),
                    }
                }
                if self.chat_twitch or self.chat_youtube or self.chat_kick
                else {}
            ),
            "profiles": [profile.to_dict() for profile in self.profiles],
            "panic": [step.to_dict() for step in self.panic],
            "micGuard": {
                "on": self.mic_guard.on,
                "talkSeconds": self.mic_guard.talk_seconds,
                "silentMinutes": self.mic_guard.silent_minutes,
                **({"source": self.mic_guard.source} if self.mic_guard.source else {}),
                "thresholdDb": self.mic_guard.threshold_db,
            },
        }

    def key(self, page: int, index: int) -> Key | None:
        if 0 <= page < len(self.pages) and 0 <= index < len(self.pages[page].keys):
            return self.pages[page].keys[index]
        return None

    def find(self, address: str) -> Key | None:
        """A key by its place on the deck in use: "page.index", or, for a key inside a
        folder, "page.index.folderPage.index". A key pinned to the bottom bar: "b.index"."""
        if isinstance(address, str) and address.startswith("b."):
            spot = address[2:]
            bar = self.profile.bar
            return bar[int(spot)] if spot.isdigit() and int(spot) < len(bar) else None
        parts = address.split(".") if isinstance(address, str) else []
        if len(parts) not in (2, 4) or not all(part.isdigit() for part in parts):
            return None
        numbers = [int(part) for part in parts]
        key = self.key(numbers[0], numbers[1])
        if len(numbers) == 2 or key is None:
            return key
        pages = key.folder
        page, index = numbers[2], numbers[3]
        if 0 <= page < len(pages) and 0 <= index < len(pages[page].keys):
            return pages[page].keys[index]
        return None


# Reading


def parse(data: Any) -> Settings:
    """Check a settings file's contents and turn them into Settings. Raises SettingsError."""
    if not isinstance(data, dict):
        raise SettingsError(["The settings file isn't a JSON object."])
    version = data.get("version")
    if type(version) is int and version > VERSION:
        raise SettingsTooNew(["These settings come from a newer version of the app."])
    if type(version) is not int or version not in (1, VERSION):
        raise SettingsError([f"Unknown settings version: {version!r}."])
    if version == 1:
        data = upgrade_v1(data)

    problems: list[str] = []
    profiles = _profiles(data.get("profiles"), problems)
    names = [profile.name for profile in profiles]
    active = names.index(data["activeProfile"]) if data.get("activeProfile") in names else 0
    panic = _panic(data.get("panic", []), problems)
    mic_guard = _mic_guard(data.get("micGuard", {}), problems)
    welcomed = data.get("welcomed", False)
    if not isinstance(welcomed, bool):
        problems.append("welcomed: must be true or false.")
        welcomed = False
    use_obs = data.get("useObs", True)
    if not isinstance(use_obs, bool):
        problems.append("useObs: must be true or false.")
        use_obs = True
    chat = data.get("chat", {})
    if not isinstance(chat, dict) or not all(
        isinstance(chat.get(key, ""), str) and len(chat.get(key, "")) <= 200
        for key in ("twitch", "youtube", "kick")
    ):
        problems.append("chat: a Twitch channel, a YouTube link and a Kick channel, as text.")
        chat = {}
    me = data.get("me", {})
    if (
        not isinstance(me, dict)
        or not isinstance(me.get("name", ""), str)
        or me.get("color", "") not in ("", *ME_COLORS)
    ):
        problems.append(f"me: a name and one of {', '.join(ME_COLORS)}.")
        me = {}
    if problems:
        raise SettingsError(problems)
    return Settings(
        profiles,
        panic,
        mic_guard,
        active,
        welcomed,
        use_obs,
        chat.get("twitch", ""),
        chat.get("youtube", ""),
        " ".join(me.get("name", "").split())[:MAX_LABEL],
        me.get("color", ""),
        data.get("soundsOnLaptop", False) is True,
        data.get("checkUpdates", False) is True,
        chat.get("kick", ""),
        me.get("icon", "") if me.get("icon", "") in ME_ICONS else "",
    )


def upgrade_v1(data: dict[str, Any]) -> dict[str, Any]:
    """Version 1 had one list of pages; it becomes the "Streaming" profile."""
    upgraded = {key: value for key, value in data.items() if key != "pages"}
    upgraded["version"] = VERSION
    upgraded["profiles"] = [{"name": DEFAULT_PROFILE, "pages": data.get("pages")}]
    upgraded["activeProfile"] = DEFAULT_PROFILE
    return upgraded


EXTRA_TABS = ("sounds", "chat")  # the phone pages the app adds to every deck


def parse_tabs(order: Any, hide: Any) -> tuple[tuple[str, ...], tuple[str, ...]]:
    """A deck's tab order and hidden tabs, cleaned: unknown words dropped, never an
    error (a bad value just means the usual order)."""
    tokens: list[str] = []
    if isinstance(order, list):
        seen: set[str] = set()
        for token in order[:200]:
            if token == "page" or (token in EXTRA_TABS and token not in seen):
                tokens.append(token)
                seen.add(token)
    hidden = tuple(t for t in EXTRA_TABS if t in hide) if isinstance(hide, list) else ()
    return tuple(tokens), hidden


def _profiles(raw: Any, problems: list[str]) -> tuple[Profile, ...]:
    if not isinstance(raw, list) or not raw:
        problems.append("profiles: there must be at least one profile.")
        return ()
    if len(raw) > MAX_PROFILES:
        problems.append(f"profiles: at most {MAX_PROFILES}.")
    profiles = []
    seen: set[str] = set()
    for p, profile in enumerate(raw[:MAX_PROFILES]):
        where = f"profiles[{p}]"
        if not isinstance(profile, dict):
            problems.append(f"{where}: not a profile.")
            continue
        name = _label(profile.get("name"), f"{where}.name", problems)
        if name.lower() in seen:
            problems.append(f"{where}.name: two profiles are called {name!r}.")
        seen.add(name.lower())
        pages = _pages(profile.get("pages"), problems, f"{where}.pages")
        switch = profile.get("switchWhen", {})
        apps, on_live = _switch_when(switch, f"{where}.switchWhen", problems)
        hours = parse_hours(
            switch.get("hours") if isinstance(switch, dict) else None,
            f"{where}.switchWhen.hours",
            problems,
        )
        bar = parse_bar(profile.get("bar", []), problems, f"{where}.bar")
        show_bar = profile.get("showBar")
        if show_bar is not None and not isinstance(show_bar, bool):
            problems.append(f"{where}.showBar: must be true or false.")
            show_bar = None
        tab_order, hide_tabs = parse_tabs(profile.get("tabOrder"), profile.get("hideTabs"))
        profiles.append(
            Profile(name, pages, apps, on_live, hours, bar, show_bar, tab_order, hide_tabs)
        )
    return tuple(profiles)


def parse_bar(raw: Any, problems: list[str], at: str = "bar") -> tuple[Key, ...]:
    """Keys pinned to the phone's bottom bar: up to two, and no folders."""
    if not isinstance(raw, list):
        problems.append(f"{at}: not a list.")
        return ()
    if len(raw) > MAX_BAR_KEYS:
        problems.append(f"{at}: at most {MAX_BAR_KEYS} keys on the bottom bar.")
    keys = []
    for k, key in enumerate(raw[:MAX_BAR_KEYS]):
        parsed = _key(key, f"{at}[{k}]", problems, False)
        if parsed is None:
            continue
        if parsed.is_folder:
            problems.append(f"{at}[{k}]: a folder can't go on the bottom bar.")
            continue
        keys.append(parsed)
    return tuple(keys)


def parse_hours(raw: Any, where: str, problems: list[str]) -> Hours | None:
    """Working hours: {"days": ["mon", ...], "from": "09:00", "to": "17:30"}, or none."""
    if raw is None:
        return None
    if not isinstance(raw, dict):
        problems.append(f"{where}: not an object.")
        return None
    days_raw = raw.get("days", [])
    if not isinstance(days_raw, list) or not days_raw:
        problems.append(f"{where}.days: pick at least one day.")
        return None
    days = []
    for day in days_raw:
        if not isinstance(day, str) or day.lower() not in DAY_NAMES:
            problems.append(f'{where}.days: {day!r} isn\'t a day like "mon".')
            return None
        number = DAY_NAMES.index(day.lower())
        if number not in days:
            days.append(number)
    times = []
    for key in ("from", "to"):
        value = raw.get(key)
        if not isinstance(value, str) or not re.fullmatch(r"([01]\d|2[0-3]):[0-5]\d", value):
            problems.append(f"{where}.{key}: a time like 09:00.")
            return None
        times.append(value)
    if times[0] == times[1]:
        problems.append(f"{where}: the start and end are the same time.")
        return None
    return Hours(tuple(sorted(days)), times[0], times[1])


def parse_key(raw: Any, where: str, problems: list[str]) -> Key | None:
    """Check one key, as the editor's Try it sends it. Adds to `problems`."""
    return _key(raw, where, problems)


def parse_switch_when(raw: Any, where: str, problems: list[str]) -> tuple[tuple[str, ...], bool]:
    """Check a deck's "switch to me when" rules, as the app window sends them."""
    return _switch_when(raw, where, problems)


def _switch_when(raw: Any, where: str, problems: list[str]) -> tuple[tuple[str, ...], bool]:
    """When a deck switches onto the phone by itself: programs in front, going live."""
    if not isinstance(raw, dict):
        problems.append(f"{where}: not an object.")
        return (), False
    apps = raw.get("apps", [])
    if not isinstance(apps, list) or len(apps) > MAX_SWITCH_APPS:
        problems.append(f"{where}.apps: a list of up to {MAX_SWITCH_APPS} program names.")
        apps = []
    names = []
    for app in apps:
        if not isinstance(app, str) or not app.strip() or len(app) > 60 or "|" in app:
            problems.append(f'{where}.apps: {app!r} isn\'t a program name like "zoom.exe".')
            continue
        name = app.strip().lower()
        if name not in names:
            names.append(name)
    live = raw.get("live", False)
    if not isinstance(live, bool):
        problems.append(f"{where}.live: must be true or false.")
        live = False
    return tuple(names), live


def _pages(
    raw: Any, problems: list[str], at: str = "pages", in_folder: bool = False
) -> tuple[Page, ...]:
    most = MAX_FOLDER_PAGES if in_folder else MAX_PAGES
    if not isinstance(raw, list) or not raw:
        problems.append(f"{at}: there must be at least one page.")
        return ()
    if len(raw) > most:
        problems.append(f"{at}: at most {most}.")
    pages = []
    for p, page in enumerate(raw[:most]):
        where = f"{at}[{p}]"
        if not isinstance(page, dict):
            problems.append(f"{where}: not a page.")
            continue
        name = _label(page.get("name"), f"{where}.name", problems)
        keys_raw = page.get("keys", [])
        if not isinstance(keys_raw, list):
            problems.append(f"{where}.keys: not a list.")
            keys_raw = []
        if len(keys_raw) > MAX_KEYS_PER_PAGE:
            problems.append(f"{where}.keys: at most {MAX_KEYS_PER_PAGE} on a page.")
        keys = []
        for k, key in enumerate(keys_raw[:MAX_KEYS_PER_PAGE]):
            parsed = _key(key, f"{where}.keys[{k}]", problems, in_folder)
            if parsed is not None:
                keys.append(parsed)
        pages.append(Page(name, tuple(keys)))
    return tuple(pages)


def parse_pages(raw: Any, problems: list[str], at: str = "pages") -> tuple[Page, ...]:
    """Check a list of pages, as templates and imports need. Adds to `problems`."""
    return _pages(raw, problems, at)


def parse_profiles(raw: Any, problems: list[str]) -> tuple[Profile, ...]:
    """Check a list of profiles (decks), as a decks file needs. Adds to `problems`."""
    return _profiles(raw, problems)


def _key(raw: Any, where: str, problems: list[str], in_folder: bool = False) -> Key | None:
    if not isinstance(raw, dict):
        problems.append(f"{where}: not a key.")
        return None
    label = _label(raw.get("label"), f"{where}.label", problems)
    icon = raw.get("icon", "")
    if not isinstance(icon, str) or len(icon) > MAX_LABEL:
        problems.append(f"{where}.icon: must be a short name.")
        icon = ""
    color = raw.get("color", "")
    if color not in ("", *KEY_COLORS):
        problems.append(f"{where}.color: one of {', '.join(KEY_COLORS)}.")
        color = ""
    key = _key_body(raw, where, problems, in_folder, label, icon)
    if key is not None and color:
        key = replace(key, color=color)
    if key is not None and raw.get("hidden") is True:
        key = replace(key, hidden=True)
    if key is not None and "second" in raw:
        key = _two_way(key, raw["second"], f"{where}.second", problems)
    return key


def _two_way(key: Key, raw: Any, where: str, problems: list[str]) -> Key | None:
    """A two-way key's second job: an action or steps of its own, never a folder."""
    if key.is_folder:
        problems.append(f"{where}: a folder can't be two-way.")
        return None
    if isinstance(raw, dict) and ("folder" in raw or "second" in raw):
        problems.append(f"{where}: the second job is an action or steps, nothing more.")
        return None
    second = _key(raw, where, problems, in_folder=True)
    return replace(key, second=second) if second is not None else None


def _key_body(
    raw: dict[str, Any], where: str, problems: list[str], in_folder: bool, label: str, icon: str
) -> Key | None:
    """What a key does: a folder of keys, several steps, or one action."""
    if "folder" in raw:
        if "action" in raw or "steps" in raw:
            problems.append(f'{where}: a folder holds keys; it has no "action" or "steps".')
            return None
        if in_folder:
            problems.append(f"{where}: a folder can't hold another folder.")
            return None
        before = len(problems)
        pages = _pages(raw["folder"], problems, f"{where}.folder", in_folder=True)
        return Key.folder_of(label, pages, icon) if len(problems) == before else None
    if "steps" in raw:
        if "action" in raw:
            problems.append(f'{where}: a key has "action" or "steps", not both.')
            return None
        steps = _steps(raw["steps"], f"{where}.steps", problems)
        return Key(label, steps[0], icon, steps[1:]) if steps else None
    action = action_from(raw.get("action"), f"{where}.action", problems)
    if action is not None and REGISTRY[action.do].step_only:
        problems.append(f"{where}.action: a wait can only be one of several steps.")
        return None
    return Key(label, action, icon) if action is not None else None


def _steps(raw: Any, where: str, problems: list[str]) -> tuple[Action, ...]:
    """The steps of one key, run in order. Empty if they can't be used."""
    if not isinstance(raw, list) or not raw:
        problems.append(f"{where}: a list of at least one step.")
        return ()
    if len(raw) > MAX_STEPS:
        problems.append(f"{where}: at most {MAX_STEPS} steps in one key.")
        return ()
    before = len(problems)
    steps = [action_from(step, f"{where}[{s}]", problems) for s, step in enumerate(raw)]
    if len(problems) > before:
        return ()
    done = [step for step in steps if step is not None]
    if all(REGISTRY[step.do].step_only for step in done):
        problems.append(f"{where}: needs at least one step that does something.")
        return ()
    waiting = sum(float(step.fields["seconds"]) for step in done if step.do == "wait")
    if waiting > MAX_WAIT_TOTAL:
        problems.append(f"{where}: at most {MAX_WAIT_TOTAL:g} seconds of waiting in one key.")
        return ()
    return tuple(done)


def _panic(raw: Any, problems: list[str]) -> tuple[Action, ...]:
    if not isinstance(raw, list):
        problems.append("panic: not a list of steps.")
        return ()
    steps = []
    for s, step in enumerate(raw):
        action = action_from(step, f"panic[{s}]", problems)
        if action is None:
            continue
        if action.do not in PANIC_ACTIONS:
            allowed = ", ".join(sorted(PANIC_ACTIONS))
            problems.append(f"panic[{s}]: Panic steps can be {allowed}; not {action.do!r}.")
            continue
        steps.append(action)
    return tuple(steps)


def _mic_guard(raw: Any, problems: list[str]) -> MicGuardSettings:
    if not isinstance(raw, dict):
        problems.append("micGuard: not an object.")
        return MicGuardSettings()
    defaults = MicGuardSettings()
    talk = _number(raw.get("talkSeconds", defaults.talk_seconds), 2, 10, "micGuard.talkSeconds")
    silent = _number(
        raw.get("silentMinutes", defaults.silent_minutes), 1, 30, "micGuard.silentMinutes"
    )
    threshold = _number(
        raw.get("thresholdDb", defaults.threshold_db), -90, 0, "micGuard.thresholdDb"
    )
    for value in (talk, silent, threshold):
        if isinstance(value, str):
            problems.append(value)
    source = raw.get("source", "")
    if not isinstance(source, str) or len(source) > 500:
        problems.append("micGuard.source: must be the name of a sound input in OBS.")
        source = ""
    on = raw.get("on", True)
    if not isinstance(on, bool):
        problems.append("micGuard.on: must be true or false.")
        on = True
    return MicGuardSettings(
        talk if isinstance(talk, float) else defaults.talk_seconds,
        silent if isinstance(silent, float) else defaults.silent_minutes,
        source.strip(),
        threshold if isinstance(threshold, float) else defaults.threshold_db,
        on,
    )


def action_from(raw: Any, where: str, problems: list[str]) -> Action | None:
    """Check one action. Adds to `problems` and returns None if it can't be used."""
    if not isinstance(raw, dict) or not isinstance(raw.get("do"), str):
        problems.append(f'{where}: an action needs "do".')
        return None
    do = raw["do"]
    if do not in REGISTRY:
        problems.append(f"{where}: unknown action {do!r}.")
        return None
    spec = REGISTRY[do].fields
    fields: dict[str, str] = {}
    before = len(problems)
    for item in spec:
        if item.name not in raw:
            if item.required:
                problems.append(f"{where}: {do!r} needs {item.name!r}.")
            continue
        value = raw[item.name]
        if item.kind == "seconds" and _is_number(value):
            value = f"{value:g}"  # a number typed into the file by hand
        error = _field_problem(item.kind, value)
        if error:
            problems.append(f"{where}.{item.name}: {error}")
        else:
            fields[item.name] = value
    extra = sorted(set(raw) - {"do"} - {item.name for item in spec})
    if extra:
        problems.append(f"{where}: {do!r} doesn't take {', '.join(extra)}.")
    return Action(do, fields) if len(problems) == before else None


def _field_problem(kind: str, value: Any) -> str | None:
    if not isinstance(value, str) or not value.strip():
        return "must be text."
    if len(value) > 500:
        return "too long."
    if kind == "cut" and value != "cut":
        return 'the only transition here is "cut".'
    if kind == "media" and value not in MEDIA_KEYS:
        return f"must be one of {', '.join(MEDIA_KEYS)}."
    if kind == "url" and not value.startswith(("https://", "http://")):
        return "must start with https:// or http://."
    if kind == "seconds":
        try:
            seconds = float(value)
        except ValueError:
            seconds = math.nan
        if not 0.1 <= seconds <= MAX_WAIT_SECONDS:  # also false for nan
            return f"must be a number of seconds from 0.1 to {MAX_WAIT_SECONDS:g}."
    return None


def _is_number(value: Any) -> bool:
    return isinstance(value, int | float) and not isinstance(value, bool)


def _label(value: Any, where: str, problems: list[str]) -> str:
    if not isinstance(value, str) or not value.strip():
        problems.append(f"{where}: must be text.")
        return ""
    if len(value) > MAX_LABEL:
        problems.append(f"{where}: at most {MAX_LABEL} characters.")
    return value.strip()


def _number(value: Any, low: float, high: float, where: str) -> float | str:
    if (
        isinstance(value, bool)
        or not isinstance(value, int | float)
        or not math.isfinite(value)
        or not low <= value <= high
    ):
        return f"{where}: must be a number from {low:g} to {high:g}."
    return float(value)


# The phone's limits


def laptop_only_changes(before: Settings, after: Settings) -> list[str]:
    """Keys a phone tried to add or change that run a program, shortcut or website.

    An edit that comes from a phone is refused if this list isn't empty. Moving,
    relabelling, copying or deleting such a key is fine: it runs nothing new. Making one,
    or changing what it runs, happens on the laptop only.
    """
    existing = {
        (step.do, tuple(sorted(step.fields.items())))
        for key in leaf_keys(before.all_pages())
        for step in key.steps
        if step.laptop_only
    }
    return [
        key.label
        for key in leaf_keys(after.all_pages())
        if any(
            step.laptop_only and (step.do, tuple(sorted(step.fields.items()))) not in existing
            for step in key.steps
        )
    ]


# The file


@dataclass(frozen=True)
class Loaded:
    settings: Settings
    problem: str = ""  # plain English, shown once in the tray if not empty
    backup: Path | None = None  # where a broken file was moved


def load(path: Path) -> Loaded:
    """Read the settings file. A missing file gives a fresh deck.

    A broken file is moved aside, never deleted, and a fresh deck is used. A file from
    a newer app raises SettingsTooNew and is left alone, so a downgrade loses nothing.
    """
    try:
        text = path.read_text(encoding="utf-8-sig")  # Notepad may add a byte-order mark
    except FileNotFoundError:
        return Loaded(Settings())
    try:
        data = json.loads(text)
        settings = parse(data)
        if isinstance(data, dict) and data.get("version") == 1:
            # Keep the old file as it was, then write the new shape.
            write_whole_file(_free_name(path, "v1-backup"), text)
            save(path, settings)
        return Loaded(settings)
    except SettingsTooNew:
        raise
    except (ValueError, SettingsError) as error:
        backup = _free_name(path, f"broken-{time.strftime('%Y%m%d-%H%M%S')}")
        path.replace(backup)
        detail = "; ".join(error.problems[:3]) if isinstance(error, SettingsError) else ""
        message = (
            "Your settings file couldn't be read, so a fresh deck was started. "
            f"The old file is saved as {backup.name}."
        )
        return Loaded(Settings(), f"{message} {detail}".strip(), backup)


def _free_name(path: Path, tag: str) -> Path:
    candidate = path.with_name(f"{path.stem}.{tag}{path.suffix}")
    number = 2
    while candidate.exists():
        candidate = path.with_name(f"{path.stem}.{tag}-{number}{path.suffix}")
        number += 1
    return candidate


def save(path: Path, settings: Settings) -> None:
    """Write the settings, swapping in a whole new file."""
    write_whole_file(path, json.dumps(settings.to_dict(), indent=2, ensure_ascii=False) + "\n")
