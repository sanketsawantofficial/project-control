"""The laptop app window: its page, and the /api it reads and acts through.

Part of `Server` (web/server.py): a mixin that uses the server's shared state
(self.hub, self.phones, self.token, self.allowed_hosts, ...).
"""

import asyncio
import dataclasses
import json
import logging
import time
from html import escape
from typing import Any

from aiohttp import web

from project_control import APP_NAME, __version__
from project_control.constants import (
    DESKTOP_FILES,
    OBS_PASSWORD_FILE,
)
from project_control.core import sharing, sounds, templates
from project_control.core.actions import LaptopActionError, Outcome
from project_control.core.autoswitch import APP_NAMES, app_name
from project_control.core.buildinfo import build_info
from project_control.core.micguard import calibrate
from project_control.core.registry import action_types
from project_control.core.settings import Settings, SettingsError, parse
from project_control.system.icon import ico_bytes
from project_control.system.net import is_this_computer
from project_control.web.connection_check import report, run_checks
from project_control.web.qr import qr_svg

log = logging.getLogger(__name__)

# What the app window can do to the decks (profiles)
PROFILE_ACTIONS = (
    "add_templates",
    "use_profile",
    "rename_profile",
    "remove_profile",
    "skip_welcome",
)
SHARE_ACTIONS = ("export", "import_check", "import")


class AppWindowRoutes:
    """The laptop app window: its page, and the /api it reads and acts through."""

    @property
    def app_url(self) -> str:
        return f"http://127.0.0.1:{self.port}/app?t={self.token}"

    async def _favicon(self, request: web.Request) -> web.StreamResponse:
        if self._icon is None:
            self._icon = ico_bytes((16, 32, 48, 64, 256))
        return web.Response(body=self._icon, content_type="image/x-icon")

    async def _app_page(self, request: web.Request) -> web.StreamResponse:
        self._check_laptop(request, request.query.get("t"))
        page = (DESKTOP_FILES / "index.html").read_text(encoding="utf-8")
        return web.Response(
            text=page.replace("{{APP_NAME}}", escape(APP_NAME)), content_type="text/html"
        )

    async def _app_file(self, request: web.Request) -> web.StreamResponse:
        name = request.match_info["name"]
        kinds = {"desktop.css": "text/css", "desktop.js": "text/javascript"}
        if name not in kinds or not is_this_computer(request.remote):
            raise web.HTTPNotFound()
        return web.FileResponse(DESKTOP_FILES / name, headers={"Content-Type": kinds[name]})

    async def _api_state(self, request: web.Request) -> web.StreamResponse:
        self._check_laptop(request, request.query.get("t"))
        hub = self.hub
        live = hub.live
        mic_guard = hub.settings.mic_guard
        return web.json_response(
            {
                "app": APP_NAME,
                "version": __version__,
                "build": build_info(),
                "state": hub.state_message(),
                "alerts": list(live.alerts.values()) if live else [],
                "phonesConnected": hub.phone_count,
                "phones": [
                    {
                        "id": p.id,
                        "name": p.name,
                        "paired": p.paired_at,
                        "online": bool(self._sockets.get(p.id)),
                        "seen": self.last_seen.get(p.id),
                        "kind": p.kind,
                    }
                    for p in self.phones.paired()
                ],
                "waiting": [{"id": w.id, "name": w.name} for w in self._waiting.values()],
                "deck": hub.deck_message(),
                "micGuard": {
                    "on": mic_guard.on,
                    "thresholdDb": mic_guard.threshold_db,
                    "mic": live.mic if live else None,
                },
                "dockUrl": self.dock_url,
                "settings": hub.settings.to_dict(),
                "actionTypes": action_types(),
                "templates": [template.summary() for template in templates.catalogue()],
                "precheck": [check.to_dict() for check in hub.before_live()],
                "missingScenes": hub.missing_scenes(),
                "missingVertical": hub.missing_scenes(vertical=True),
                "appNames": APP_NAMES,
                "suggest": hub.suggestions(),
                "sounds": [
                    {"id": s.id, "name": s.name, "volume": s.volume, "hidden": s.hidden}
                    for s in hub.sounds.sounds
                ],
                "soundMaster": hub.sounds.master,
                "updates": hub.updates.info(),
                "backups": [b.info() for b in hub.backups.list()] if hub.backups else [],
                "phoneAddress": self.phone_address,
            }
        )

    async def _api_sound(self, request: web.Request) -> web.StreamResponse:
        """A sound file the person picked in the Sounds page: kept in the sounds folder on
        this laptop. The file comes as the request's body (up to 15 MB)."""
        origin = request.headers.get("Origin", "")
        if origin.removeprefix("http://") not in self.allowed_hosts:
            raise web.HTTPForbidden(text="Wrong origin.")
        self._check_laptop(request, request.query.get("t"))
        chunks: list[bytes] = []
        size = 0
        async for chunk in request.content.iter_chunked(64 * 1024):
            size += len(chunk)
            if size > sounds.MAX_BYTES:
                return web.json_response(
                    {"ok": False, "text": "That file is too big: 15 MB at most"}
                )
            chunks.append(chunk)
        try:
            sound = self.hub.sounds.add(
                request.query.get("name"), request.query.get("file", ""), b"".join(chunks)
            )
        except ValueError as error:
            return web.json_response({"ok": False, "text": str(error)})
        self.hub.sounds_changed()
        return web.json_response({"ok": True, "text": f"Added {sound.name}", "id": sound.id})

    async def _api_do(self, request: web.Request) -> web.StreamResponse:
        body = await self._json_body(request)
        what = body.get("what")
        hub = self.hub
        if what == "panic":
            outcome = await hub.panic()
            return web.json_response({"ok": outcome.ok, "text": outcome.text})
        if what == "undo":
            outcome = await hub.undo()
            return web.json_response({"ok": outcome.ok, "text": outcome.text})
        if what == "quit":
            # Everything stops: the phone link, Mic Guard, the tray. OBS and the stream
            # carry on. A moment's delay so this answer reaches the window first.
            if self.quit_app is None:
                return web.json_response({"ok": False, "text": "Quit from the tray instead."})
            asyncio.get_running_loop().call_later(0.3, self.quit_app)
            return web.json_response({"ok": True, "text": f"{APP_NAME} has stopped."})
        if what == "pair":
            phone = self.phones.add(str(body.get("name") or "Phone")[:40])
            link = f"{self.phone_address}/#p={phone.id}&s={phone.secret}"
            return web.json_response({"ok": True, "qr": qr_svg(link), "name": phone.name})
        if what == "code":
            return web.json_response(
                {"ok": True, "code": self.new_code(), "address": self.phone_address}
            )
        if what == "approve":
            waiting = self._waiting.get(str(body.get("id", "")))
            if waiting is not None and not waiting.approved.done():
                waiting.approved.set_result(body.get("answer") == "yes")
            return web.json_response({"ok": True})
        if what == "remove":
            phone_id = str(body.get("id", ""))
            removed = self.phones.remove(phone_id)
            if removed:
                self.close_phone(phone_id)
            return web.json_response({"ok": removed, "text": "Removed" if removed else "Not found"})
        if what == "rename_phone":
            renamed = self.phones.rename(str(body.get("id", "")), str(body.get("name", "")))
            text = f"Renamed to {renamed.name}" if renamed else "Type a name"
            return web.json_response({"ok": renamed is not None, "text": text})
        if what == "mic_guard_on":
            settings = hub.settings
            mic_guard = dataclasses.replace(settings.mic_guard, on=bool(body.get("on")))
            hub.change_settings(dataclasses.replace(settings, mic_guard=mic_guard))
            return web.json_response({"ok": True})
        if what == "check":
            checks = await run_checks(self)
            return web.json_response({"ok": True, "checks": checks, "report": report(checks)})
        if what == "obs_filters":
            return web.json_response(
                {"ok": True, "filters": await hub.obs_filters(str(body.get("source", "")))}
            )
        if what == "obs_lists":
            return web.json_response({"ok": True, **await hub.obs_lists()})
        if what == "save_deck":
            return web.json_response(
                self._save_deck(
                    body.get("pages"),
                    body.get("panic"),
                    body.get("profile"),
                    body.get("bar"),
                    body.get("showBar", "unchanged"),
                    body.get("tabs"),
                )
            )
        if what == "suggest_apply":
            outcome = hub.apply_suggestion(body.get("kind"))
            return web.json_response({"ok": outcome.ok, "text": outcome.text})
        if what == "sound_master":
            volume = hub.sounds.set_master(body.get("volume"))
            if volume is None:
                return web.json_response({"ok": False, "text": "Pick a volume"})
            await hub.sound_player.master_changed()
            return web.json_response({"ok": True, "text": f"All sounds at {volume}%"})
        if what in ("sound_play", "sound_stop", "sound_change", "sound_delete", "sound_move"):
            return web.json_response(await self._sound(what, body))
        if what == "sounds_where":
            on_laptop = body.get("laptop") is True
            hub.change_settings(dataclasses.replace(hub.settings, sounds_on_laptop=on_laptop))
            text = "Sounds play on this laptop" if on_laptop else "Sounds play into OBS"
            return web.json_response({"ok": True, "text": text})
        if what == "press":  # a key clicked on the Deck page: the same as a phone tap
            outcome = await hub.press(hub.deck_id, body.get("key"))
            return web.json_response({"ok": outcome.ok, "text": outcome.text})
        if what == "deck_tabs":
            outcome = hub.set_tabs(body.get("order"), body.get("hide"))
            return web.json_response({"ok": outcome.ok, "text": outcome.text})
        if what == "me":
            outcome = hub.set_me(body.get("name"), body.get("color"), body.get("icon"))
            return web.json_response({"ok": outcome.ok, "text": outcome.text})
        if what == "chat":
            outcome = await hub.set_chat(body.get("twitch"), body.get("youtube"), body.get("kick"))
            return web.json_response({"ok": outcome.ok, "text": outcome.text})
        if what == "try_key":
            outcome = await hub.try_key(body.get("key"))
            return web.json_response({"ok": outcome.ok, "text": outcome.text})
        if what == "updates":
            on = body.get("on") is True
            hub.change_settings(dataclasses.replace(hub.settings, check_updates=on))
            hub.updates.turn(on)
            text = "You'll hear when a new version is out" if on else "Update checks are off"
            return web.json_response({"ok": True, "text": text})
        if what == "obs_password":
            return web.json_response(self._obs_password(body.get("password")))
        if what == "open_website":
            try:
                # Only the website's own pages: never an address from the request
                pages = {
                    "": "",
                    "docs": "/docs/index.html",
                    "privacy": "/privacy.html",
                    "terms": "/terms.html",
                    "licenses": "/licenses.html",
                }
                page = pages.get(str(body.get("page") or ""), "")
                await hub.laptop.open_website(hub.updates.info()["website"] + page)
            except LaptopActionError as error:
                return web.json_response({"ok": False, "text": str(error)})
            return web.json_response({"ok": True, "text": "Opening the website"})
        if what in ("backup_now", "backup_restore", "backup_delete"):
            return web.json_response(self._backup(what, body.get("id")))
        if what == "start_over":
            return web.json_response(
                self._start_over(body.get("phones") is True, body.get("counts") is True)
            )
        if what == "use_obs":
            outcome = await hub.set_use_obs(body.get("on") is not False)
            return web.json_response({"ok": outcome.ok, "text": outcome.text})
        if what == "usage_forget":
            hub.usage.forget()
            return web.json_response({"ok": True, "text": "Key counts forgotten"})
        if what == "running_apps":
            programs = await hub.laptop.running_apps()
            return web.json_response(
                {"ok": True, "apps": [{"program": p, "name": app_name(p)} for p in programs]}
            )
        if what == "switch_rules":
            outcome = hub.set_switch_rules(
                str(body.get("name", "")), body.get("apps"), body.get("live"), body.get("hours")
            )
            return web.json_response({"ok": outcome.ok, "text": outcome.text})
        if what in PROFILE_ACTIONS:
            outcome = await self._profiles(what, body)
            return web.json_response({"ok": outcome.ok, "text": outcome.text})
        if what in SHARE_ACTIONS:
            return web.json_response(self._share(what, body))
        if what == "add_scenes":
            names = body.get("names")
            if not isinstance(names, list):
                return web.json_response({"ok": False, "text": "Pick the scenes first."})
            vertical = body.get("vertical")
            vertical = [str(name) for name in vertical][:200] if isinstance(vertical, list) else []
            outcome = hub.add_scenes([str(name) for name in names][:200], vertical)
            return web.json_response({"ok": outcome.ok, "text": outcome.text})
        if what == "fix":
            outcome = await hub.fix(body.get("what_fix"))
            return web.json_response({"ok": outcome.ok, "text": outcome.text})
        if what in ("mic_quiet", "mic_talk"):
            return web.json_response(await self._mic_step(what))
        raise web.HTTPBadRequest(text="Unknown.")

    def _obs_password(self, typed: Any) -> dict[str, Any]:
        """OBS's password, typed when OBS's own settings can't be found or are out of date.
        Kept on this laptop only; never shown again, never in Copy details."""
        password = typed.strip() if isinstance(typed, str) else ""
        if len(password) > 200 or not password.isprintable():
            return {"ok": False, "text": "That doesn't look like OBS's password"}
        self.hub.obs_password = password
        if self.data_folder is not None:
            from project_control.utils.files import write_whole_file

            path = self.data_folder / OBS_PASSWORD_FILE
            try:
                if password:
                    write_whole_file(path, password + "\n")
                else:
                    path.unlink(missing_ok=True)
            except OSError as error:
                log.warning("Couldn't keep OBS's password: %s", error)
        if not password:
            return {"ok": True, "text": "Typed password removed"}
        return {"ok": True, "text": "Trying it now: the page updates in a few seconds"}

    async def _sound(self, what: str, body: dict[str, Any]) -> dict[str, Any]:
        """The Sounds page: try a sound, stop, rename, set its volume, order, delete."""
        hub, sound_id = self.hub, body.get("id")
        if what == "sound_play":
            outcome = await hub.play_sound(sound_id)
            return {"ok": outcome.ok, "text": outcome.text}
        if what == "sound_stop":
            outcome = await hub.sound_player.stop()
            return {"ok": outcome.ok, "text": outcome.text}
        if what == "sound_change":
            changed = hub.sounds.change(
                sound_id, body.get("name"), body.get("volume"), body.get("hidden")
            )
            if changed is None:
                return {"ok": False, "text": "That sound isn't there any more"}
            hub.sounds_changed()
            return {"ok": True, "text": f"Saved {changed.name}"}
        if what == "sound_move":
            ok = hub.sounds.move(sound_id, body.get("to"))
            hub.sounds_changed()
            return {"ok": ok, "text": "Moved" if ok else "That sound isn't there any more"}
        ok = hub.sounds.delete(sound_id)
        hub.sounds_changed()
        return {"ok": ok, "text": "Deleted" if ok else "That sound isn't there any more"}

    def _backup(self, what: str, name: Any) -> dict[str, Any]:
        """Settings › Backups: one of your own now, one put back (the decks in use become
        the automatic backup first, so a Restore can be undone), or one deleted."""
        backups = self.hub.backups
        if backups is None:
            return {"ok": False, "text": "Backups aren't kept here"}
        if what == "backup_now":
            made = backups.save_now()
            return {"ok": True, "text": "Backed up" if made else "Already backed up: no changes"}
        if what == "backup_delete":
            done = backups.delete(name)
            return {"ok": done, "text": "Backup deleted" if done else "That backup isn't there"}
        restored = backups.read(name)
        if restored is None:
            return {"ok": False, "text": "That backup can't be read"}
        backups.before_save(force=True)
        self.hub.change_settings(restored)
        return {"ok": True, "text": "Restored. The decks you had are the automatic backup now"}

    def _start_over(self, phones: bool, counts: bool) -> dict[str, Any]:
        """Everything back to a new install: decks, Panic, Mic Guard, the first question.
        A copy of the old settings is kept first, so nothing is lost by mistake."""
        kept = ""
        if self.data_folder is not None:
            folder = self.data_folder / "before-start-over"
            stamp = time.strftime("%Y-%m-%d %H-%M-%S")
            target = folder / f"settings {stamp}.json"
            folder.mkdir(parents=True, exist_ok=True)
            target.write_text(json.dumps(self.hub.settings.to_dict(), indent=2), encoding="utf-8")
            kept = f" A copy of your old settings is in {target}."
        self.hub.change_settings(Settings())
        if phones:
            for phone in self.phones.all():
                if self.phones.remove(phone.id):
                    self.close_phone(phone.id)
        if counts:
            self.hub.usage.forget()
        return {"ok": True, "text": "Started over." + kept}

    def _save_deck(
        self,
        pages: Any,
        panic: Any,
        profile: Any = None,
        bar: Any = None,
        show_bar: Any = "unchanged",
        tabs: Any = None,
    ) -> dict[str, Any]:
        """The editor's whole deck, checked exactly like the settings file, then saved.
        `profile`: the deck that was being edited, even if another one came onto the
        phone meanwhile (decks can switch by themselves)."""
        data = self.hub.settings.to_dict()
        name = profile if isinstance(profile, str) and profile else data["activeProfile"]
        edited = next((p for p in data["profiles"] if p["name"] == name), None)
        if edited is None:
            return {"ok": False, "text": "Not saved: that deck isn't there any more."}
        edited["pages"] = pages
        if bar is not None:  # keys pinned to the phone's bottom bar
            edited["bar"] = bar
        if show_bar is None:  # the bottom bar: decided by the deck again
            edited.pop("showBar", None)
        elif show_bar != "unchanged":
            edited["showBar"] = show_bar
        if isinstance(tabs, dict):  # where Sounds and Chat sit, and which are hidden
            edited["tabOrder"] = tabs.get("order") if isinstance(tabs.get("order"), list) else []
            edited["hideTabs"] = tabs.get("hide") if isinstance(tabs.get("hide"), list) else []
        data["panic"] = panic
        try:
            settings = parse(data)
        except SettingsError as error:
            return {"ok": False, "text": "Not saved: " + "; ".join(error.problems[:3])}
        self.hub.change_settings(settings)
        return {"ok": True, "text": "Saved. Your phone has the new deck."}

    async def _profiles(self, what: str, body: dict[str, Any]) -> Outcome:
        """Decks for each use: add from the catalogue, switch, rename, remove."""
        hub = self.hub
        if what == "add_templates":
            ids = body.get("ids")
            if not isinstance(ids, list) or not all(isinstance(i, str) for i in ids):
                return Outcome(False, "Pick at least one.")
            return await hub.add_templates(ids[:20])
        if what == "skip_welcome":
            hub.skip_welcome()
            return Outcome(True, "You can add decks any time on the Deck page.")
        name = str(body.get("name", ""))
        if what == "use_profile":
            return hub.use_profile(name)
        if what == "rename_profile":
            return hub.rename_profile(name, str(body.get("new", "")))
        return hub.remove_profile(name)

    def _share(self, what: str, body: dict[str, Any]) -> dict[str, Any]:
        """Save decks to a file (the window downloads it), or add decks from one: first a
        look at what it holds, then, only when asked, the adding."""
        settings = self.hub.settings
        if what == "export":
            name = body.get("deck") or None
            if name is not None and name not in [p.name for p in settings.profiles]:
                return {"ok": False, "text": "That deck isn't there any more"}
            return {
                "ok": True,
                "file": sharing.export_decks(settings, name),
                "name": sharing.file_name(name),
            }
        text = body.get("text")
        if not isinstance(text, str):
            return {"ok": False, "text": "Pick a file first."}
        incoming = sharing.read_decks(text, settings)
        if what == "import_check":
            return incoming.summary()
        outcome = self.hub.add_decks(incoming)
        return {"ok": outcome.ok, "text": outcome.text}

    async def _mic_step(self, step: str) -> dict[str, Any]:
        live = self.hub.live
        if live is None or live.mic is None:
            return {"ok": False, "text": "Open OBS first, with your mic in it."}
        if step == "mic_quiet":
            self._quiet = await live.listen(self.mic_seconds)
            return {"ok": True, "text": "Got the quiet room."}
        result = calibrate(self._quiet, await live.listen(self.mic_seconds))
        self._quiet = []
        if not result.usable:
            return {"ok": False, "text": result.reason}
        settings = self.hub.settings
        threshold = round(result.threshold_db, 1)
        mic_guard = dataclasses.replace(settings.mic_guard, threshold_db=threshold)
        self.hub.change_settings(dataclasses.replace(settings, mic_guard=mic_guard))
        return {
            "ok": True,
            "text": (
                f"Done. Quiet room {result.quiet_db:.0f} dB, your voice {result.talk_db:.0f} dB, "
                f"warning from {threshold:.0f} dB."
            ),
        }
