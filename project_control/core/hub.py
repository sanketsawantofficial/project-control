"""The middle of the app: phones on one side, OBS and the laptop on the other.

A phone's checked message comes in (protocol.PhoneLink did the checking), the hub acts
on it and answers; OBS's confirmed state and Mic Guard's alerts go out to every phone.
"""

import asyncio
import hashlib
import json
import logging
import time
from collections.abc import Callable
from dataclasses import replace
from datetime import datetime
from typing import Any

from project_control import APP_NAME
from project_control.core import precheck, templates
from project_control.core.actions import ActionRunner, Laptop, LaptopActionError, Outcome
from project_control.core.autoswitch import AutoSwitch
from project_control.core.backups import Backups
from project_control.core.chat import ChatFeed, kick_channel, twitch_channel, youtube_chat_url
from project_control.core.deckgen import deck_from_obs, find_camera, scene_key, vertical_scene_key
from project_control.core.levels import fader_db
from project_control.core.live import Live
from project_control.core.precheck import Check
from project_control.core.previews import Previews
from project_control.core.registry import REGISTRY
from project_control.core.settings import (
    MAX_KEYS_PER_PAGE,
    MAX_LABEL,
    MAX_PROFILES,
    ME_COLORS,
    Action,
    Key,
    Page,
    Profile,
    Settings,
    leaf_keys,
    parse_hours,
    parse_key,
    parse_switch_when,
    parse_tabs,
)
from project_control.core.sharing import Incoming, free_name
from project_control.core.sounds import SoundLibrary, SoundPlayer
from project_control.core.updates import UpdateCheck
from project_control.core.usage import Usage, favourites_first, into_folder
from project_control.link.protocol import VERSION
from project_control.obs.client import ObsClient, ObsError

log = logging.getLogger(__name__)

Message = dict[str, Any]
Send = Callable[[Message], None]


class Hub:
    def __init__(
        self,
        settings: Settings,
        laptop: Laptop,
        save: Callable[[Settings], None] | None = None,
    ):
        self.settings = settings
        self._save = save
        self.laptop = laptop
        self.runner = ActionRunner(None, laptop)
        self.live: Live | None = None
        self.obs_problem = "Looking for OBS…"
        # True when running against the stand-in OBS ("try without OBS"): every screen
        # says so, because a deck that works there does nothing in the real OBS.
        self.practice = False
        self.obs_password = ""  # typed on Check connection when OBS's own file isn't found
        # What the app found out about OBS on its last try, for "Check connection".
        self.obs_details: dict[str, Any] = {}
        self._phones: dict[int, Send] = {}
        self.autoswitch = AutoSwitch(self)
        self.usage = Usage(None)  # key counts for favourites; app.py gives it a file
        self._second: dict[tuple[str, str], bool] = {}  # two-way keys on their second job
        self.chat = ChatFeed(lambda message: self.broadcast({"v": VERSION, **message}))
        self._was_on_air = False
        self.chat.on_air = lambda: self._on_air(self.state_message())
        self.previews = Previews(
            lambda: self.live.obs if self.live is not None else None,
            self.deck_scenes,
            lambda: self.live.scene if self.live is not None else "",
            lambda message: self.broadcast({"v": VERSION, **message}),
        )
        self.updates = UpdateCheck(lambda: None)  # the app window asks for it with its state
        self.backups: Backups | None = None  # app.py gives it the backups folder
        self.sounds = SoundLibrary(None)  # app.py gives it the sounds folder
        self.sound_player = SoundPlayer(
            self.sounds,
            lambda: self.live.obs if self.live is not None and self.settings.use_obs else None,
            lambda: self.live.scene if self.live is not None else "",
            lambda path: self.laptop.play_sound(path),
        )
        self._next = 0

    # Phones

    def add_phone(self, send: Send) -> int:
        """A phone joined. It gets the deck, the state and any alert showing now."""
        self._next += 1
        self._phones[self._next] = send
        send(self.deck_message())
        send(self.state_message())
        if self.settings.chat_twitch or self.settings.chat_youtube or self.settings.chat_kick:
            send({"v": VERSION, "type": "chat", **self.chat.info()})
        if self.live is not None:
            for alert in self.live.alerts.values():
                send(alert)
        return self._next

    def remove_phone(self, phone: int) -> None:
        self._phones.pop(phone, None)

    @property
    def phone_count(self) -> int:
        return len(self._phones)

    def broadcast(self, message: Message) -> None:
        for send in list(self._phones.values()):
            send(message)

    # Messages out

    @property
    def deck_id(self) -> str:
        text = json.dumps(self.settings.to_dict(), sort_keys=True)
        return hashlib.sha256(text.encode()).hexdigest()[:12]

    def deck_message(self) -> Message:
        """Labels, icons and kinds only: what a key runs stays on the laptop."""
        pages = [
            {
                "name": page.name,
                "keys": [_key_info(key) for key in page.keys],
            }
            for page in self.settings.pages
        ]
        return {
            "v": VERSION,
            "type": "deck",
            "id": self.deck_id,
            "app": APP_NAME,
            "pages": pages,
            "bar": [_key_info(key) for key in self.settings.profile.bar],
            "showBar": self.settings.profile.show_bar,
            "tabs": {
                "order": list(self.settings.profile.tab_order),
                "hide": list(self.settings.profile.hide_tabs),
            },
            "me": {"name": self.settings.me_name, "color": self.settings.me_color},
            "sounds": [sound.info() for sound in self.sounds.sounds],
            "panic": bool(self.settings.panic),
            "profile": self.settings.profile.name,
            "profiles": [profile.name for profile in self.settings.profiles],
            "usesObs": self.uses_obs,
            # Any key for the vertical canvas: then the phone shows the vertical stream too.
            "vertical": any(
                step.do.startswith("vertical.")
                for key in leaf_keys(self.settings.profile.every_page)
                for step in key.steps
            ),
        }

    def state_message(self) -> Message:
        if self.live is None:
            state: Message = {
                "v": VERSION,
                "type": "state",
                "obs": "closed",
                "text": self.obs_problem,
            }
        else:
            state = self.live.state()
        state["canUndo"] = self.runner.can_undo
        # Two-way keys whose next tap runs their second job, on the deck in use
        state["second"] = sorted(
            address for (deck, address), on in self._second.items() if on and deck == self.deck_id
        )
        state["usesObs"] = self.uses_obs
        state["profile"] = self.settings.profile.name
        state["practice"] = self.practice
        state["now"] = int(time.time())  # so the phone can run the live clock on laptop time
        return state

    def _send_state(self) -> None:
        state = self.state_message()
        self.broadcast(state)
        on_air = self._on_air(state)
        if on_air and not self._was_on_air:
            self.chat.went_live()  # YouTube chat: look for the new stream at once
        self._was_on_air = on_air
        # The live deck, if one is set, follows the stream (as OBS confirmed it).
        self._say(self.autoswitch.live_changed(bool(state.get("live"))))

    @staticmethod
    def _on_air(state: Message) -> bool:
        vertical = state.get("vertical")
        return bool(state.get("live")) or bool(isinstance(vertical, dict) and vertical.get("live"))

    def _say(self, outcome: Outcome | None) -> None:
        """A short message on every phone, for something the laptop did by itself."""
        if outcome is not None:
            self.broadcast({"v": VERSION, "type": "toast", "text": outcome.text})

    async def watch_front_app(self, every: float = 1.5) -> None:
        """Decks that switch by themselves when a program comes to the front. Looks only
        while some deck asks for it, and reads only the program's file name."""
        while True:
            await asyncio.sleep(every)
            now = datetime.now()  # this laptop's own clock, for working hours
            self._say(self.autoswitch.hours_tick(now.weekday(), now.hour * 60 + now.minute))
            if not self.autoswitch.watches_apps:
                continue
            try:
                program = await self.laptop.front_app()
            except (OSError, LaptopActionError):
                continue
            self._say(self.autoswitch.front_changed(program))

    def set_switch_rules(self, name: str, apps: Any, live: Any, hours: Any = None) -> Outcome:
        """When a deck comes onto the phone by itself. Only one deck is the live deck."""
        problems: list[str] = []
        names, on_live = parse_switch_when({"apps": apps, "live": live}, "rules", problems)
        working = parse_hours(hours, "Working hours", problems) if hours else None
        if problems:
            return Outcome(False, problems[0])
        if name not in [profile.name for profile in self.settings.profiles]:
            return Outcome(False, "That deck isn't there any more")
        profiles = tuple(
            replace(profile, apps=names, on_live=on_live, hours=working)
            if profile.name == name
            else replace(profile, on_live=profile.on_live and not on_live)
            for profile in self.settings.profiles
        )
        self.change_settings(replace(self.settings, profiles=profiles))
        if not names and not on_live and working is None:
            return Outcome(True, f"{name} switches only when you pick it")
        return Outcome(True, f"{name} switches by itself")

    # OBS coming and going

    async def attach(self, obs: ObsClient) -> None:
        live = Live(
            obs,
            self.settings.mic_guard,
            on_state=lambda _: self._send_state() if self.live is live else None,
            on_alert=self.broadcast,
        )
        self.runner = ActionRunner(obs, self.laptop)
        self.runner.before_live = self.before_live
        self.runner.vertical = lambda: live.vertical
        await live.start()
        self.sound_player.follow(obs)  # a finished sound never replays when OBS starts
        self.live = live
        self._send_state()

    def deck_scenes(self) -> list[str]:
        """The scenes the deck in use has keys for, in deck order: the ones worth a picture."""
        found: list[str] = []
        for key in leaf_keys(self.settings.profile.every_page):
            for step in key.steps:
                name = step.fields.get("name") if step.do == "scene" else None
                if isinstance(name, str) and name and name not in found:
                    found.append(name)
        return found[:24]

    def detach(self, problem: str) -> None:
        if self.live is not None:
            for kind in list(self.live.alerts):
                self.broadcast({"v": VERSION, "type": "alert_clear", "kind": kind})
        self.live = None
        self.runner = ActionRunner(None, self.laptop)
        self.obs_problem = problem
        self._send_state()

    def use_settings(self, settings: Settings) -> None:
        """New settings from Setup: every phone gets the new deck."""
        self.settings = settings
        if self.live is not None:
            self.live.retune(settings.mic_guard)
        self.broadcast(self.deck_message())
        self._send_state()  # which deck is in use, and whether it talks about OBS

    def change_settings(self, settings: Settings) -> None:
        """A change made in Setup: saved to the file, then used at once."""
        if self._save is not None:
            self._save(settings)
        self.use_settings(settings)

    # Messages in

    async def handle(self, message: Message, reply: Send | None = None) -> Message | None:
        """Act on one checked phone message and return the answer for that phone.
        `reply` reaches that phone alone, before the answer (a key's steps as they run)."""
        kind, n = message.get("type"), message.get("n")
        if kind == "press":

            def progress(step: int, of: int, wait: float) -> None:
                if reply is not None:
                    news = {"v": VERSION, "type": "progress", "n": n, "step": step, "of": of}
                    reply({**news, "wait": wait} if wait else news)

            outcome = await self.press(message.get("deck"), message.get("key"), progress)
        elif kind == "panic":
            outcome = await self.panic()
        elif kind == "undo":
            outcome = await self.undo()
        elif kind == "mic_guard":
            outcome = await self.mic_guard_answer(message.get("answer"))
        elif kind == "profile":
            outcome = self.use_profile(str(message.get("name", "")))
        elif kind == "mic":
            outcome = await self.mic()
        elif kind == "level":
            outcome = await self.level(
                message.get("which"), message.get("volume"), message.get("mute")
            )
        elif kind == "sound":
            outcome = await self.play_sound(message.get("id"))
        elif kind == "sound_stop":
            outcome = await self.sound_player.stop()
        elif kind == "previews":
            self.previews.ask(message.get("on") is True)  # scene pictures, while wanted
            outcome = Outcome(True, "")
        elif kind == "golive":
            outcome = await self.go_live()
        elif kind == "fix":
            outcome = await self.fix(message.get("what"))
        elif kind == "opened":
            log.info("Phone page opened in %s ms", message.get("ms"))
            return None
        else:
            outcome = Outcome(False, "The laptop app doesn't know that yet. Update it.")
        ack = {"v": VERSION, "type": "ack", "n": n, "ok": outcome.ok, "toast": outcome.text}
        if outcome.check is not None:
            ack["check"] = list(outcome.check)  # what still stands between you and going live
        return ack

    async def press(
        self, deck: Any, key: Any, progress: Callable[[int, int, float], None] | None = None
    ) -> Outcome:
        if deck != self.deck_id:
            return Outcome(False, "The deck changed. Try again.")
        found = self.settings.find(key) if isinstance(key, str) else None
        if found is None:
            return Outcome(False, "That key isn't on the deck any more.")
        if found.is_folder:
            return Outcome(False, "That's a folder: it opens on the phone.")
        deck_name = self.settings.profile.name
        side = (self.deck_id, key)
        second = found.second is not None and self._second.get(side, False)
        doing = found.second if second and found.second is not None else found
        if doing.multi:
            outcome = await self.runner.run_steps(doing.label, doing.steps, progress)
        else:
            outcome = await self.runner.run(doing.action)
        if outcome.ok:
            self.usage.count(deck_name, found)  # for favourites, kept on the laptop only
            if found.second is not None:  # a two-way key: the other job next time
                self._second[side] = not second
                self._send_state()
        return outcome

    # The sound board (core/sounds.py)

    def use_sound_library(self, library: SoundLibrary) -> None:
        self.sounds = library
        self.sound_player.library = library

    async def play_sound(self, sound_id: Any) -> Outcome:
        return await self.sound_player.play(sound_id, into_obs=not self.settings.sounds_on_laptop)

    def sounds_changed(self) -> None:
        """The library changed on the laptop: every phone gets the new list."""
        self.broadcast(self.deck_message())

    def set_tabs(self, order: Any, hide: Any) -> Outcome:
        """Where Sounds and Chat sit among this deck's pages on the phone, and whether
        they show (Deck › Pages on the phone)."""
        tab_order, hide_tabs = parse_tabs(order, hide)
        profiles = list(self.settings.profiles)
        active = self.settings.active
        profiles[active] = replace(profiles[active], tab_order=tab_order, hide_tabs=hide_tabs)
        self.change_settings(replace(self.settings, profiles=tuple(profiles)))
        return Outcome(True, "Pages on the phone saved")

    def set_me(self, name: Any, color: Any) -> Outcome:
        """The person's own name and avatar colour (Settings › You), shown on every phone."""
        name = " ".join(str(name or "").split())[:MAX_LABEL]
        color = color if color in ME_COLORS else ""
        self.change_settings(replace(self.settings, me_name=name, me_color=color if name else ""))
        return Outcome(True, f"Hi, {name}!" if name else "Your name is cleared")

    async def set_chat(self, twitch: Any, youtube: Any, kick: Any = "") -> Outcome:
        """The chat the phones show (Settings › Live chat). Blank turns it off."""
        twitch = str(twitch or "").strip()
        youtube = str(youtube or "").strip()
        kick = str(kick or "").strip()
        if twitch and not twitch_channel(twitch):
            return Outcome(False, "That isn't a Twitch channel name, like yourname")
        if kick and not kick_channel(kick):
            return Outcome(False, "That isn't a Kick channel name, like yourname")
        if youtube and not youtube_chat_url(youtube):
            return Outcome(False, "Paste your YouTube channel (@name) or your stream's link")
        self.change_settings(
            replace(
                self.settings,
                chat_twitch=twitch_channel(twitch) if twitch else "",
                chat_youtube=youtube,
                chat_kick=kick_channel(kick) if kick else "",
            )
        )
        await self.chat.use(
            self.settings.chat_twitch, self.settings.chat_youtube, self.settings.chat_kick
        )
        if not twitch and not youtube and not kick:
            return Outcome(True, "Live chat is off")
        return Outcome(True, "Live chat is on your phone: tap Chat at the top")

    async def try_key(self, raw: Any) -> Outcome:
        """Run a key from the editor, before it is saved: from the laptop window only.
        Checked exactly like a key in the settings file; not counted as a favourite."""
        problems: list[str] = []
        key = parse_key(raw, "key", problems)
        if key is None or problems:
            return Outcome(False, "Can't try it yet: " + (problems[0] if problems else "?"))
        if key.is_folder:
            return Outcome(False, "A folder opens on the phone: nothing to try here")
        if key.multi:
            return await self.runner.run_steps(key.label, key.steps)
        return await self.runner.run(key.action)

    async def panic(self) -> Outcome:
        """From the phone, the tray or the laptop keyboard."""
        outcome = await self.runner.panic(self.settings.panic)
        self._send_state()
        return outcome

    async def undo(self) -> Outcome:
        outcome = await self.runner.undo()
        self._send_state()
        return outcome

    # Scenes in OBS that have no key yet (added to OBS after the deck was made)

    def missing_scenes(self, *, vertical: bool = False) -> list[str]:
        """OBS's scenes (or the vertical canvas's) that the deck in use has no key for."""
        live = self.live
        if live is None or not self.uses_obs or (vertical and live.vertical is None):
            return []
        do = "vertical.scene" if vertical else "scene"
        keyed = {
            step.fields.get("name")
            for key in leaf_keys(self.settings.profile.every_page)
            for step in key.steps
            if step.do == do
        }
        scenes = live.vertical.scenes if vertical and live.vertical else live.scenes
        return [name for name in scenes if name not in keyed]

    def add_scenes(self, names: list[str], vertical_names: list[str] = ()) -> Outcome:
        """A key for each of these scenes, after the deck's other scene keys; vertical
        scenes go on the "Vertical" page."""
        wanted = [name for name in self.missing_scenes() if name in names]
        upright = [n for n in self.missing_scenes(vertical=True) if n in vertical_names]
        if not wanted and not upright:
            return Outcome(False, "Those scenes have keys already")
        pages = list(self.settings.pages)
        if wanted:
            counts = [sum(1 for key in page.keys if key.action.do == "scene") for page in pages]
            at = counts.index(max(counts)) if counts and max(counts) else 0
            pages, _ = _append_keys(pages, at, [scene_key(name) for name in wanted], "Scenes")
        if upright:
            names_now = [page.name for page in pages]
            if "Vertical" in names_now:
                at = names_now.index("Vertical")
            else:
                pages.append(Page("Vertical"))
                at = len(pages) - 1
            keys = [vertical_scene_key(name) for name in upright]
            pages, _ = _append_keys(pages, at, keys, "Vertical")
        self.change_settings(self.settings.with_pages(tuple(pages)))
        count = len(wanted) + len(upright)
        return Outcome(True, f"Added {count} scene {'key' if count == 1 else 'keys'}")

    async def obs_filters(self, source: str) -> list[str]:
        """A source's filters, for the editor's Filter on/off key."""
        if self.live is None or not source:
            return []
        try:
            listed = await self.live.obs.call("GetSourceFilterList", {"sourceName": source})
        except ObsError:
            return []
        return [
            str(f.get("filterName")) for f in listed.get("filters") or [] if f.get("filterName")
        ]

    async def obs_lists(self) -> dict[str, list[str]]:
        """Scene and source names from OBS, for the deck editor's pickers."""
        if self.live is None:
            return {"scenes": [], "sources": [], "verticalScenes": []}
        scenes, _ = await self.live.obs.scene_list()
        inputs = (await self.live.obs.call("GetInputList")).get("inputs") or []
        vertical: list[str] = []
        if self.live.vertical is not None:
            await self.live.vertical.refresh()  # scenes added since; the plugin never says
            vertical = list(self.live.vertical.scenes)
        return {
            "scenes": scenes,
            "sources": [i["inputName"] for i in inputs],
            "verticalScenes": vertical,
        }

    # Profiles

    @property
    def uses_obs(self) -> bool:
        """Whether the deck in use has any OBS key, and OBS is on in Settings. Without one,
        nobody is told about OBS."""
        return self.settings.use_obs and any(
            _needs_obs(step)
            for key in leaf_keys(self.settings.profile.every_page)
            for step in key.steps
        )

    async def set_use_obs(self, on: bool) -> Outcome:
        """OBS on or off for this app (Settings). Off: a control deck for work only, and
        the app lets go of OBS (app.follow_obs stops looking for it)."""
        self.change_settings(replace(self.settings, use_obs=on))
        if not on and self.live is not None:
            await self.live.obs.close()  # follow_obs sees it closed, and stays away
        return Outcome(True, "OBS is on: the app looks for it" if on else "OBS is off")

    def use_profile(self, name: str) -> Outcome:
        """Show another profile on every phone (from a phone or the app window)."""
        names = [profile.name for profile in self.settings.profiles]
        if name not in names:
            return Outcome(False, "That deck isn't there any more")
        self.change_settings(replace(self.settings, active=names.index(name)))
        return Outcome(True, f"{name} deck")

    async def add_templates(self, ids: list[str]) -> Outcome:
        """Add a profile for each chosen starting point; Streaming is built from OBS."""
        profiles = list(self.settings.profiles)
        # A first deck that was never used makes way for the chosen ones.
        blank_start = not self.settings.welcomed and len(profiles) == 1 and _is_blank(profiles[0])
        if blank_start:
            profiles = []
        panic = self.settings.panic
        taken = {profile.name.lower() for profile in profiles}
        added = []
        for template_id in ids:
            template = templates.by_id(template_id)
            if template is None or len(profiles) >= MAX_PROFILES:
                continue
            name = template.name
            if name.lower() in taken:
                if not template.repeatable:
                    continue  # one Meetings deck is enough
                name = free_name(name, taken)  # another empty deck: "My deck 2"
            pages, bar = template.pages, template.bar
            if template.from_obs and self.live is not None:
                from_obs = await deck_from_obs(self.live.obs)
                pages, bar = from_obs.pages, from_obs.profile.bar
                panic = panic or from_obs.panic
            if template.camera and self.live is not None:  # the person's own camera
                camera = await find_camera(self.live.obs)
                first = pages[0]
                if camera and len(first.keys) < MAX_KEYS_PER_PAGE:
                    cam = Key("Cam", Action("show.toggle", {"source": camera}), "camera")
                    pages = (replace(first, keys=(*first.keys, cam)), *pages[1:])
            profiles.append(Profile(name, pages, bar=bar, show_bar=template.show_bar))
            taken.add(name.lower())
            added.append(name)
        if not profiles:  # nothing chosen: keep the deck there was
            profiles = list(self.settings.profiles)
        names = [profile.name for profile in profiles]
        # The first new deck goes on the phone; with nothing new, the deck in use stays.
        show = added[0] if added else self.settings.profile.name
        active = names.index(show) if show in names else 0
        # The first answer to "What will you use it for?" says whether OBS is part of it:
        # only work decks, and the app is a control deck for work. A streaming deck, any
        # time, turns OBS back on.
        chosen = [templates.by_id(template_id) for template_id in ids]
        streams = any(template is not None and template.from_obs for template in chosen)
        use_obs = True if streams else (self.settings.use_obs if self.settings.welcomed else False)
        if not added:
            use_obs = self.settings.use_obs
        self.change_settings(
            replace(
                self.settings,
                profiles=tuple(profiles),
                panic=panic,
                welcomed=True,
                active=active,
                use_obs=use_obs,
            )
        )
        if not added:
            return Outcome(True, "Nothing new to add")
        return Outcome(True, "Added: " + ", ".join(added))

    def add_decks(self, incoming: Incoming) -> Outcome:
        """Add the decks a file brought (see core/sharing.py), after the person said yes.
        The deck in use stays in use, unless it was the unused empty one."""
        if not incoming.ok:
            return Outcome(False, incoming.problems[0] if incoming.problems else "No decks")
        keeping = () if incoming.replaces_blank else self.settings.profiles
        current = self.settings.profile.name
        profiles = (*keeping, *incoming.decks)
        names = [profile.name for profile in profiles]
        active = names.index(current) if current in names else len(keeping)
        self.change_settings(
            replace(self.settings, profiles=profiles, active=active, welcomed=True)
        )
        return Outcome(True, "Added: " + ", ".join(deck.name for deck in incoming.decks))

    def rename_profile(self, old: str, new: str) -> Outcome:
        new = new.strip()[:40]
        names = [profile.name for profile in self.settings.profiles]
        if old not in names or not new:
            return Outcome(False, "Type a name")
        if new.lower() in {n.lower() for n in names if n != old}:
            return Outcome(False, f"There's already a deck called {new}")
        profiles = tuple(
            replace(profile, name=new) if profile.name == old else profile
            for profile in self.settings.profiles
        )
        self.change_settings(replace(self.settings, profiles=profiles))
        return Outcome(True, f"Renamed to {new}")

    def remove_profile(self, name: str) -> Outcome:
        profiles = [p for p in self.settings.profiles if p.name != name]
        if len(profiles) == len(self.settings.profiles):
            return Outcome(False, "That deck isn't there any more")
        if not profiles:
            return Outcome(False, "Keep at least one deck")
        current = self.settings.profile.name
        names = [p.name for p in profiles]
        active = names.index(current) if current in names else 0
        self.change_settings(replace(self.settings, profiles=tuple(profiles), active=active))
        return Outcome(True, f"Removed {name}")

    def skip_welcome(self) -> None:
        self.change_settings(replace(self.settings, welcomed=True))

    async def mic(self) -> Outcome:
        """The Mic button on the phone's bar: mute or unmute the mic Mic Guard watches."""
        if self.live is None:
            return Outcome(False, "OBS is closed")
        if not self.live.mic:
            return Outcome(False, "No mic found in OBS")
        return await self.runner.run(Action("mute.toggle", {"source": self.live.mic}))

    async def level(self, which: Any, volume: Any, mute: Any) -> Outcome:
        """The phone's Levels: the mic's or desktop audio's volume (0 to 100, where OBS's
        fader sits) or its mute. Only those two: the phone never names a source."""
        live = self.live
        if live is None:
            return Outcome(False, "OBS is closed")
        name = (
            {"mic": live.mic, "desktop": live.desktop}.get(which)
            if isinstance(which, str)
            else None
        )
        if not name:
            return Outcome(False, "That sound isn't in OBS any more")
        if isinstance(mute, bool):
            return await self.runner.run(Action("mute" if mute else "unmute", {"source": name}))
        if isinstance(volume, bool) or not isinstance(volume, int) or not 0 <= volume <= 100:
            return Outcome(False, "The laptop couldn't read that. Reload the page.")
        try:
            await live.obs.call(
                "SetInputVolume",
                {"inputName": name, "inputVolumeDb": fader_db(volume)},
                timeout=2.0,
            )
        except ObsError as error:
            log.info("A volume from the phone failed: %s", error)
            return Outcome(False, f"OBS didn't change {name}")
        return Outcome(True, "")  # the slider shows what OBS confirms, from its event

    # Favourites (core/usage.py): suggestions from key counts, applied only when asked

    def suggestions(self) -> dict[str, list[str]]:
        profile = self.settings.profile
        return {
            "favourites": [key.label for key in self.usage.favourites(profile)],
            "lessUsed": [key.label for key in self.usage.less_used(profile)],
        }

    def apply_suggestion(self, kind: Any) -> Outcome:
        profile = self.settings.profile
        if kind == "favourites":
            keys = self.usage.favourites(profile)
            changed = favourites_first(profile, keys) if keys else None
            words = "Your most-used keys are first"
        elif kind == "less_used":
            keys = self.usage.less_used(profile)
            changed = into_folder(profile, keys) if keys else None
            words = "Less-used keys are in a folder"
        else:
            changed, words = None, ""
        if changed is None:
            return Outcome(False, "Nothing to change right now")
        self.change_settings(self.settings.with_pages(changed.pages))
        return Outcome(True, words)

    # The check before going live (core/precheck.py)

    def before_live(self, *, vertical: bool = False) -> list[Check]:
        return precheck.before_live(self.live, self.settings, self.practice, vertical=vertical)

    def _still_to_fix(self) -> tuple[dict[str, Any], ...]:
        return tuple(check.to_dict() for check in precheck.problems(self.before_live()))

    async def go_live(self) -> Outcome:
        """Start the stream after the person saw the check and chose to go live."""
        outcome = await self.runner.run(Action("stream.start"), checked=True)
        self._send_state()
        return outcome

    async def fix(self, what: Any) -> Outcome:
        """One tap from the check: put one problem right, then say what's left."""
        live = self.live
        if live is None:
            return Outcome(False, "OBS is closed", ())
        if what == "unmute" and live.mic:
            outcome = await self.runner.run(Action("unmute", {"source": live.mic}))
            await _settled(lambda: not live.mic_muted)
        elif what == "replay":
            try:
                await live.obs.call("StartReplayBuffer")
                outcome = Outcome(True, "Replay buffer on")
            except ObsError:
                outcome = Outcome(False, "OBS couldn't start the replay buffer")
            await _settled(lambda: live.replay is True)
        elif what == "micguard":
            mic_guard = replace(self.settings.mic_guard, on=True)
            self.change_settings(replace(self.settings, mic_guard=mic_guard))
            outcome = Outcome(True, "Mic Guard is on")
        else:
            outcome = Outcome(False, "That can't be fixed from here")
        return replace(outcome, check=self._still_to_fix())

    async def mic_guard_answer(self, answer: Any) -> Outcome:
        live = self.live
        if live is None:
            return Outcome(False, "OBS is closed")
        if answer == "meant_it":
            live.meant_it()
            return Outcome(True, "OK. Mic Guard is quiet until you unmute.")
        if answer == "unmute" and live.mic:
            return await self.runner.run(Action("unmute", {"source": live.mic}))
        return Outcome(False, "There's no mic to unmute")


def _append_keys(pages: list[Page], at: int, keys: list[Key], name: str) -> tuple[list[Page], int]:
    """Add keys to a page, starting a new page ("Scenes 2") when one is full."""
    for key in keys:
        if len(pages[at].keys) >= MAX_KEYS_PER_PAGE:
            pages.insert(at + 1, Page(f"{name} {at + 2}"))
            at += 1
        pages[at] = replace(pages[at], keys=(*pages[at].keys, key))
    return pages, at


async def _settled(done: Callable[[], bool], seconds: float = 0.5) -> None:
    """Wait a moment for OBS's own report of a change (it can follow the reply)."""
    deadline = time.monotonic() + seconds
    while not done() and time.monotonic() < deadline:
        await asyncio.sleep(0.02)


def _icon_for(action: Action) -> str:
    kind = REGISTRY.get(action.do)
    return kind.icon if kind else "app"


def _key_info(key: Key) -> Message:
    """What the phone needs to draw a key: never what it runs."""
    info = _key_kind(key)
    if key.color:
        info["color"] = key.color
    if key.second is not None:  # two-way: the phone shows what the next tap does
        other = _key_kind(key.second)
        info["second"] = {"label": other["label"], "icon": other["icon"]}
        info["needsObs"] = info["needsObs"] or other["needsObs"]
    return info


def _key_kind(key: Key) -> Message:
    if key.is_folder:
        return {
            "label": key.label,
            "icon": key.icon or "folder",
            "kind": "group",
            "needsObs": False,
            "hold": False,
            "pages": [
                {"name": page.name, "keys": [_key_info(inside) for inside in page.keys]}
                for page in key.folder
            ],
        }
    if key.multi:
        doing = [step for step in key.steps if step.do != "wait"]
        return {
            "label": key.label,
            "icon": key.icon or "steps",
            "kind": "steps",
            "needsObs": any(_needs_obs(step) for step in doing),
            "hold": any(_hold(step) for step in doing),  # ends a stream: must be held
            "steps": len(key.steps),  # waits count: the phone says "Step 2 of 4"
        }
    return {
        "label": key.label,
        # The key's own icon, or its action's from the registry.
        "icon": key.icon or _icon_for(key.action),
        "kind": key.action.do,
        "needsObs": _needs_obs(key.action),
        "hold": _hold(key.action),
        **_target(key.action),
    }


def _hold(action: Action) -> bool:
    kind = REGISTRY.get(action.do)
    return bool(kind and kind.hold)


def _is_blank(profile: Profile) -> bool:
    return all(not page.keys for page in profile.pages)


def _needs_obs(action: Action) -> bool:
    kind = REGISTRY.get(action.do)
    return kind.needs_obs if kind else True


def _target(action: Action) -> Message:
    """What a key's light follows on the phone: its scene, or its source."""
    if action.do == "scene":
        return {"scene": action.fields["name"]}
    if action.do == "vertical.scene":
        return {"vscene": action.fields["name"]}
    if action.do in ("mute", "unmute", "mute.toggle"):
        return {"source": action.fields["source"]}
    return {}
