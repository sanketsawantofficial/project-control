"""'A new version is out': off unless turned on; asks the website for version.json only."""

import asyncio

from project_control import __version__
from project_control.core.settings import Settings, parse
from project_control.core.updates import UpdateCheck, is_newer, version_tuple, website_version


def test_versions_compare_as_numbers():
    assert version_tuple("0.10.0") == (0, 10, 0)
    assert version_tuple("1.2") == (1, 2)
    assert version_tuple("v1.2") == () and version_tuple(None) == ()
    assert is_newer("0.10.0", "0.9.9") and not is_newer("0.9.9", "0.10.0")
    assert not is_newer("junk", "0.1.0") and not is_newer(__version__)


async def test_the_website_is_asked_for_its_version_only():
    asked = []

    async def fetch(url):
        asked.append(url)
        return {"version": "99.0.0", "build": "7"}

    assert await website_version(fetch) == "99.0.0"
    assert asked == ["https://krez-control.netlify.app/version.json"]

    async def broken(url):
        raise OSError("offline")

    assert await website_version(broken) == ""

    async def odd(url):
        return {"version": "<script>"}

    assert await website_version(odd) == ""


async def test_off_unless_turned_on_and_a_newer_one_is_shown():
    changes = []
    check = UpdateCheck(lambda: changes.append(1))
    calls = []

    async def fetch(url):
        calls.append(url)
        return {"version": "99.0.0"}

    check.fetch = fetch
    await asyncio.sleep(0.01)
    assert calls == []  # never asked while off
    check.turn(True)
    await asyncio.sleep(0.05)
    assert check.info()["newer"] == "99.0.0" and len(calls) == 1 and changes
    check.turn(False)
    assert check.info()["newer"] == ""


def test_the_choice_is_kept_in_the_settings():
    from dataclasses import replace

    assert "checkUpdates" not in Settings().to_dict()
    data = replace(Settings(), check_updates=True).to_dict()
    assert data["checkUpdates"] is True and parse(data).check_updates
