"""Practice mode is unmistakable, and "Check connection" names the broken link."""

import socket

import aiohttp
import pytest

from project_control.core.actions import FakeLaptop
from project_control.core.deckgen import build_deck
from project_control.core.hub import Hub
from project_control.link.pairing import PairedPhones
from project_control.obs import ObsClient
from project_control.obs.fake import FakeObs
from project_control.web.connection_check import report, run_checks
from project_control.web.server import Server


def free_port() -> int:
    with socket.socket() as probe:
        probe.bind(("127.0.0.1", 0))
        return probe.getsockname()[1]


@pytest.fixture
async def setup(tmp_path):
    async with FakeObs(password="secret-pass") as fake:
        hub = Hub(build_deck(fake.scenes, mic="Mic/Aux", camera="", replay=False), FakeLaptop())
        server = Server(hub, PairedPhones(tmp_path / "p.json"))
        server.phone_address = "http://192.168.1.23:8765"
        yield fake, hub, server


def by_title(checks):
    return {c["title"]: c for c in checks}


async def test_practice_mode_is_the_first_red_line(setup):
    fake, hub, server = setup
    hub.practice = True
    checks = await run_checks(server)
    assert checks[0]["state"] == "bad" and "practice" in checks[0]["detail"]
    assert hub.state_message()["practice"] is True


async def test_remote_control_off_says_how_to_turn_it_on(setup):
    fake, hub, server = setup
    hub.obs_details.update(settings_file="C:/x/config.json", enabled=False, problem="off")
    hub.obs_problem = "Remote control is off in OBS."
    checks = by_title(await run_checks(server))
    assert checks["Remote control in OBS"]["state"] == "bad"
    assert "Enable WebSocket server" in checks["Remote control in OBS"]["fix"]
    assert checks["OBS answers"]["state"] == "bad"


async def test_a_working_link_is_all_green_up_to_the_phone(setup):
    fake, hub, server = setup
    hub.obs_details.update(settings_file="C:/x/config.json", enabled=True, password_found=True)
    obs = ObsClient(fake.host, fake.port, "secret-pass")
    await obs.connect()
    await hub.attach(obs)
    checks = by_title(await run_checks(server))
    assert checks["OBS's settings"]["state"] == "ok"
    assert checks["Password"]["state"] == "ok"
    assert checks["OBS answers"]["state"] == "ok" and "5 scenes" in checks["OBS answers"]["detail"]
    assert checks["Phone"]["state"] == "warn"
    text = report(list(checks.values()))
    assert "secret-pass" not in text and server.token not in text
    await obs.close()


async def test_the_app_window_runs_the_check(tmp_path):
    hub = Hub(build_deck([], mic="", camera="", replay=False), FakeLaptop())
    server = Server(hub, PairedPhones(tmp_path / "p.json"))
    runner = await server.serve([], free_port())
    base = f"http://127.0.0.1:{server.port}"
    async with aiohttp.ClientSession() as http:
        async with http.post(
            base + "/api/do", json={"t": server.token, "what": "check"}, headers={"Origin": base}
        ) as r:
            data = await r.json()
    await runner.cleanup()
    assert data["ok"] and data["checks"] and "OBS answers" in data["report"]


async def test_when_obs_answers_nothing_before_it_shows_as_unknown(setup):
    fake, hub, server = setup
    hub.obs_details.update(settings_file="")  # OBS's file not found, yet OBS answers
    obs = ObsClient(fake.host, fake.port, "secret-pass")
    await obs.connect()
    await hub.attach(obs)
    checks = by_title(await run_checks(server))
    for title in ("OBS's settings", "Remote control in OBS", "Password", "OBS answers"):
        assert checks[title]["state"] == "ok", title
    await obs.close()


async def test_fixes_never_ask_for_command_line_flags(setup):
    fake, hub, server = setup
    hub.obs_details.update(settings_file="", problem="password")
    server.phone_address = "http://127.0.0.1:8765"
    text = report(await run_checks(server))
    assert "--obs" not in text and "restart the app" not in text


async def test_a_typed_password_is_tried_after_obs_own(tmp_path):
    import json

    from project_control.app import connect_obs, parse_args

    async with FakeObs(password="right") as fake:
        stale = tmp_path / "config.json"
        stale.write_text(
            json.dumps(
                {
                    "server_enabled": True,
                    "server_port": fake.port,
                    "auth_required": True,
                    "server_password": "old",
                }
            ),
            encoding="utf-8",
        )
        args = parse_args(["--obs-settings", str(stale), "--no-browser"])
        details: dict = {}
        with pytest.raises(Exception, match="Check connection"):
            await connect_obs(args, None, details)
        client = await connect_obs(args, None, details, typed_password="right")
        assert details["connected"] is True
        await client.close()


async def test_the_window_keeps_a_typed_password_on_this_laptop_only(setup, tmp_path):
    fake, hub, server = setup
    server.data_folder = tmp_path
    assert server._obs_password("  right  ")["ok"] is True
    assert hub.obs_password == "right"
    assert (tmp_path / "obs-password.txt").read_text().strip() == "right"
    assert server._obs_password("x\nrm")["ok"] is False
    assert server._obs_password("")["ok"] is True
    assert not (tmp_path / "obs-password.txt").exists()


async def test_a_new_wifi_is_used_without_a_restart(setup):
    fake, hub, server = setup
    runner = await server.serve([], free_port())
    try:
        await server.use_addresses(["127.0.0.2"])
        assert server.phone_address == f"http://127.0.0.2:{server.port}"
        assert f"127.0.0.2:{server.port}" in server.allowed_hosts
        assert ("127.0.0.2", server.port) in [tuple(a[:2]) for a in runner.addresses]
    finally:
        await runner.cleanup()
