"""The middle of the app: phones on one side, OBS and the laptop on the other.

A phone's checked message comes in (protocol.PhoneLink did the checking), the hub acts
on it and answers; OBS's confirmed state and Mic Guard's alerts go out to every phone.
"""

import hashlib
import json
import logging
import time
from collections.abc import Callable
from typing import Any

from project_control import APP_NAME
from project_control.core.actions import ActionRunner, Laptop, Outcome
from project_control.core.live import Live
from project_control.core.registry import REGISTRY
from project_control.core.settings import Action, Settings
from project_control.link.protocol import VERSION
from project_control.obs.client import ObsClient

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
        # What the app found out about OBS on its last try, for "Check connection".
        self.obs_details: dict[str, Any] = {}
        self._phones: dict[int, Send] = {}
        self._next = 0

    # Phones

    def add_phone(self, send: Send) -> int:
        """A phone joined. It gets the deck, the state and any alert showing now."""
        self._next += 1
        self._phones[self._next] = send
        send(self.deck_message())
        send(self.state_message())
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
                "keys": [
                    {
                        "label": key.label,
                        # The key's own icon, or its action's from the registry.
                        "icon": key.icon or _icon_for(key.action),
                        "kind": key.action.do,
                        "needsObs": _needs_obs(key.action),
                        **_target(key.action),
                    }
                    for key in page.keys
                ],
            }
            for page in self.settings.pages
        ]
        return {
            "v": VERSION,
            "type": "deck",
            "id": self.deck_id,
            "app": APP_NAME,
            "pages": pages,
            "panic": bool(self.settings.panic),
            "profile": self.settings.profile.name,
            "profiles": [profile.name for profile in self.settings.profiles],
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
        state["practice"] = self.practice
        state["now"] = int(time.time())  # so the phone can run the live clock on laptop time
        return state

    def _send_state(self) -> None:
        self.broadcast(self.state_message())

    # OBS coming and going

    async def attach(self, obs: ObsClient) -> None:
        live = Live(
            obs,
            self.settings.mic_guard,
            on_state=lambda _: self._send_state() if self.live is live else None,
            on_alert=self.broadcast,
        )
        self.runner = ActionRunner(obs, self.laptop)
        await live.start()
        self.live = live
        self._send_state()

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

    def change_settings(self, settings: Settings) -> None:
        """A change made in Setup: saved to the file, then used at once."""
        if self._save is not None:
            self._save(settings)
        self.use_settings(settings)

    # Messages in

    async def handle(self, message: Message) -> Message | None:
        """Act on one checked phone message and return the answer for that phone."""
        kind, n = message.get("type"), message.get("n")
        if kind == "press":
            outcome = await self.press(message.get("deck"), message.get("key"))
        elif kind == "panic":
            outcome = await self.panic()
        elif kind == "undo":
            outcome = await self.undo()
        elif kind == "mic_guard":
            outcome = await self.mic_guard_answer(message.get("answer"))
        elif kind == "mic":
            outcome = await self.mic()
        elif kind == "opened":
            log.info("Phone page opened in %s ms", message.get("ms"))
            return None
        else:
            outcome = Outcome(False, "The laptop app doesn't know that yet. Update it.")
        return {"v": VERSION, "type": "ack", "n": n, "ok": outcome.ok, "toast": outcome.text}

    async def press(self, deck: Any, key: Any) -> Outcome:
        if deck != self.deck_id:
            return Outcome(False, "The deck changed. Try again.")
        found = None
        if isinstance(key, str) and key.count(".") == 1:
            page, _, index = key.partition(".")
            if page.isdigit() and index.isdigit():
                found = self.settings.key(int(page), int(index))
        if found is None:
            return Outcome(False, "That key isn't on the deck any more.")
        return await self.runner.run(found.action)

    async def panic(self) -> Outcome:
        """From the phone, the tray or the laptop keyboard."""
        outcome = await self.runner.panic(self.settings.panic)
        self._send_state()
        return outcome

    async def undo(self) -> Outcome:
        outcome = await self.runner.undo()
        self._send_state()
        return outcome

    async def obs_lists(self) -> dict[str, list[str]]:
        """Scene and source names from OBS, for the deck editor's pickers."""
        if self.live is None:
            return {"scenes": [], "sources": []}
        scenes, _ = await self.live.obs.scene_list()
        inputs = (await self.live.obs.call("GetInputList")).get("inputs") or []
        return {"scenes": scenes, "sources": [i["inputName"] for i in inputs]}

    async def mic(self) -> Outcome:
        """The Mic button on the phone's bar: mute or unmute the mic Mic Guard watches."""
        if self.live is None:
            return Outcome(False, "OBS is closed")
        if not self.live.mic:
            return Outcome(False, "No mic found in OBS")
        return await self.runner.run(Action("mute.toggle", {"source": self.live.mic}))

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


def _icon_for(action: Action) -> str:
    kind = REGISTRY.get(action.do)
    return kind.icon if kind else "app"


def _needs_obs(action: Action) -> bool:
    kind = REGISTRY.get(action.do)
    return kind.needs_obs if kind else True


def _target(action: Action) -> Message:
    """What a key's light follows on the phone: its scene, or its source."""
    if action.do == "scene":
        return {"scene": action.fields["name"]}
    if action.do in ("mute", "unmute", "mute.toggle"):
        return {"source": action.fields["source"]}
    return {}
