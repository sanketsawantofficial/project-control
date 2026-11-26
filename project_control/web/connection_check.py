"""The app window's "Check connection" page: each link from the phone to OBS, in order,
with a plain fix for the first one that fails, and a report to copy when asking for help.

The report never contains a password, a pairing secret or the laptop key.
"""

import asyncio
import platform
import sys
from typing import Any

from project_control import APP_NAME, __version__
from project_control.core.buildinfo import build_label
from project_control.obs.client import ObsError
from project_control.system.net import windows_network_type

Check = dict[str, str]

OK, BAD, WARN, SKIP = "ok", "bad", "warn", "skip"
MARKS = {OK: "✔", BAD: "✘", WARN: "!", SKIP: "–"}


def _check(state: str, title: str, detail: str, fix: str = "") -> Check:
    return {"state": state, "title": title, "detail": detail, "fix": fix}


async def run_checks(server: Any) -> list[Check]:
    hub = server.hub
    details = hub.obs_details
    checks: list[Check] = []

    if hub.practice:
        checks.append(
            _check(
                BAD,
                "Your real OBS",
                "This is practice mode: a stand-in OBS. Nothing you press reaches OBS.",
                "Quit from the tray, then start the app from the Start menu "
                '(not "try without OBS").',
            )
        )
    else:
        file = details.get("settings_file", "")
        checks.append(
            _check(OK, "OBS's settings", f"Found: {file}")
            if file
            else _check(
                WARN,
                "OBS's settings",
                "Not found on this laptop.",
                "Open OBS once. If OBS still isn't found, type its password below "
                "(OBS: Tools › WebSocket Server Settings › Show Connect Info).",
            )
        )
        enabled = details.get("enabled")
        if enabled is True:
            checks.append(_check(OK, "Remote control in OBS", "Switched on."))
        elif enabled is False:
            checks.append(
                _check(
                    BAD,
                    "Remote control in OBS",
                    "Switched off, so OBS ignores the app.",
                    "In OBS: Tools › WebSocket Server Settings › "
                    "tick Enable WebSocket server › OK.",
                )
            )
        else:
            checks.append(_check(SKIP, "Remote control in OBS", "Unknown: settings not found."))
        if details.get("auth_required") is False:
            checks.append(_check(OK, "Password", "OBS asks for none."))
        elif details.get("password_found"):
            checks.append(_check(OK, "Password", "Read from OBS's settings (never shown)."))
        elif details.get("problem") == "password":
            checks.append(
                _check(
                    BAD,
                    "Password",
                    "OBS refused it.",
                    "In OBS: Tools › WebSocket Server Settings › Show Connect Info. Copy the "
                    "password, then paste it in the box below and press Use password.",
                )
            )
        else:
            checks.append(_check(SKIP, "Password", "Not checked yet."))

    answers = await _obs_answers(hub)
    if answers["state"] == OK:
        # OBS answered, so remote control is on and the password (if any) was accepted:
        # never show those as unknown next to a working connection.
        settled = {
            "OBS's settings": "Not needed: OBS answers.",
            "Remote control in OBS": "Switched on.",
            "Password": "Accepted by OBS.",
        }
        for check in checks:
            if check["title"] in settled and check["state"] in (SKIP, WARN):
                check.update(state=OK, detail=settled[check["title"]], fix="")
    checks.append(answers)

    phones = hub.phone_count
    paired = len(server.phones.paired())
    checks.append(
        _check(OK, "Phone", f"{phones} connected, {paired} paired.")
        if phones
        else _check(
            WARN,
            "Phone",
            f"None connected ({paired} paired).",
            "In this window: Phones › Show QR code, and scan it with the phone's camera.",
        )
    )

    address = server.phone_address
    if address.startswith("http://127.0.0.1"):
        checks.append(
            _check(
                BAD,
                "Home network",
                "This laptop isn't on a home network, so phones can't reach it.",
                "Connect the laptop to your Wi-Fi. The app notices within half a minute.",
            )
        )
    else:
        checks.append(_check(OK, "Address for the phone", address))
    network = await asyncio.to_thread(windows_network_type)
    if network is None:
        checks.append(_check(SKIP, "Wi-Fi type", "Only checked on Windows."))
    elif "Public" in network:
        checks.append(
            _check(
                BAD,
                "Wi-Fi type",
                f"Windows says: {network}. A Public network blocks phones.",
                "Settings › Network & internet › Wi-Fi › your network › choose Private.",
            )
        )
    else:
        checks.append(_check(OK, "Wi-Fi type", network))
    return checks


async def _obs_answers(hub: Any) -> Check:
    live = hub.live
    if live is None:
        fixes = {
            "closed": "Open OBS. The app finds it by itself within a few seconds.",
            "off": "Turn on remote control in OBS (see above).",
            "password": "See Password above.",
        }
        problem = hub.obs_details.get("problem", "")
        return _check(BAD, "OBS answers", hub.obs_problem, fixes.get(problem, ""))
    try:
        version = await live.obs.call("GetVersion", timeout=3)
        scenes, current = await live.obs.scene_list()
    except (ObsError, TimeoutError) as error:
        return _check(BAD, "OBS answers", f"Connected, but OBS didn't answer a test: {error}")
    where = "practice OBS" if hub.practice else f"OBS {version.get('obsVersion', '?')}"
    return _check(OK, "OBS answers", f"{where}: {len(scenes)} scenes, showing: {current}.")


def report(checks: list[Check]) -> str:
    """Plain text to paste in a message. No passwords or secrets."""
    lines = [
        f"{APP_NAME} {__version__} ({build_label()})",
        f"System: {platform.platform()} · Python {sys.version.split()[0]}",
        "",
    ]
    for check in checks:
        line = f"{MARKS[check['state']]} {check['title']}: {check['detail']}"
        if check["fix"]:
            line += f"  Fix: {check['fix']}"
        lines.append(line)
    return "\n".join(lines)
