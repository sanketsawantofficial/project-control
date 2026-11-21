"""Decks that come onto the phone by themselves (module 26), when the person asks for it.

A deck can name programs ("ms-teams.exe"): when one comes to the front of the laptop, the
phone shows that deck. One deck can be the live deck: it comes up when the stream starts,
and the deck from before comes back when it ends, unless the person changed it meanwhile.

Only the file name of the program in front is read, never a window title or anything on
the screen, and it never leaves the laptop. Changes are edge-triggered: the app reacts
when the program in front changes, so a deck picked by hand stays until something new.
"""

from __future__ import annotations

from typing import TYPE_CHECKING

from project_control.core.actions import Outcome

if TYPE_CHECKING:
    from project_control.core.hub import Hub

# How programs are named on screens. Anything else: its file name, without ".exe".
APP_NAMES = {
    "ms-teams.exe": "Teams",
    "teams.exe": "Teams (classic)",
    "zoom.exe": "Zoom",
    "slack.exe": "Slack",
    "discord.exe": "Discord",
    "powerpnt.exe": "PowerPoint",
    "winword.exe": "Word",
    "excel.exe": "Excel",
    "outlook.exe": "Outlook",
    "obs64.exe": "OBS",
    "obs32.exe": "OBS",
    "obs.exe": "OBS",
    "chrome.exe": "Chrome",
    "msedge.exe": "Edge",
    "firefox.exe": "Firefox",
    "spotify.exe": "Spotify",
    "code.exe": "VS Code",
    "explorer.exe": "File Explorer",
    "resolve.exe": "DaVinci Resolve",
    "adobe premiere pro.exe": "Premiere Pro",
    "capcut.exe": "CapCut",
    "photoshop.exe": "Photoshop",
}


def app_name(program: str) -> str:
    program = program.lower()
    if program in APP_NAMES:
        return APP_NAMES[program]
    base = program[:-4] if program.endswith(".exe") else program
    return base[:1].upper() + base[1:]


class AutoSwitch:
    def __init__(self, hub: Hub):
        self.hub = hub
        self._front = ""  # the program in front when we last looked
        self._live = False
        self._before_live: str | None = None  # the deck in use before going live
        self._in_hours: dict[str, bool] = {}  # each deck with working hours: inside them?
        self._before_hours: str | None = None  # the deck in use before working hours

    def hours_tick(self, weekday: int, minute: int) -> Outcome | None:
        """The laptop's clock, now (weekday 0-6, minutes since midnight). A deck comes up
        when its working hours start, and the deck from before comes back when they end,
        unless the person changed decks meanwhile. Never while live: the live deck wins."""
        settings = self.hub.settings
        said = None
        for profile in settings.profiles:
            if profile.hours is None:
                self._in_hours.pop(profile.name, None)
                continue
            inside = profile.hours.covers(weekday, minute)
            was = self._in_hours.get(profile.name)
            self._in_hours[profile.name] = inside
            if inside == was or self._live:
                continue
            current = self.hub.settings.profile.name
            if inside and current != profile.name:
                self._before_hours = current
                self.hub.use_profile(profile.name)
                said = Outcome(True, f"{profile.name} deck: working hours")
            elif not inside and was and current == profile.name:
                before, self._before_hours = self._before_hours, None
                names = [p.name for p in self.hub.settings.profiles]
                if before and before in names:
                    self.hub.use_profile(before)
                    said = Outcome(True, f"{before} deck: working hours are over")
        return said

    @property
    def watches_apps(self) -> bool:
        return any(profile.apps for profile in self.hub.settings.profiles)

    def front_changed(self, program: str) -> Outcome | None:
        """The program in front of the laptop, now. Says what it did, if anything."""
        program = program.lower()
        if program == self._front:
            return None
        self._front = program
        settings = self.hub.settings
        if not program or program in settings.profile.apps:
            return None  # nothing in front, or the deck in use is already for it
        target = next((p for p in settings.profiles if program in p.apps), None)
        if target is None:
            return None
        self.hub.use_profile(target.name)
        return Outcome(True, f"{target.name} deck: {app_name(program)} is in front")

    def live_changed(self, live: bool) -> Outcome | None:
        """The stream started or ended (as OBS confirmed)."""
        if live == self._live:
            return None
        self._live = live
        settings = self.hub.settings
        target = next((p for p in settings.profiles if p.on_live), None)
        if target is None:
            return None
        if live:
            if settings.profile.name == target.name:
                return None
            self._before_live = settings.profile.name
            self.hub.use_profile(target.name)
            return Outcome(True, f"{target.name} deck: you're live")
        before, self._before_live = self._before_live, None
        names = [profile.name for profile in settings.profiles]
        if before and before in names and settings.profile.name == target.name:
            self.hub.use_profile(before)  # the person didn't change decks while live
            return Outcome(True, f"{before} deck: the stream ended")
        return None
