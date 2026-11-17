"""Stage 1, test 1, and the shared way of reaching OBS."""

import json

import pytest

from project_control import APP_NAME
from project_control.obs.fake import FakeObs
from spikes import _common, obs_link
from spikes._common import Stop, middle, open_obs, slow_end


def scripted(*answers: str):
    """An ask() that gives prepared answers, then empty ones."""
    waiting = list(answers)

    async def ask(_prompt: str) -> str:
        return waiting.pop(0) if waiting else ""

    return ask


def settings_file(folder, fake: FakeObs, **changes):
    data = {
        "server_enabled": True,
        "server_port": fake.port,
        "auth_required": bool(fake.password),
        "server_password": fake.password,
        **changes,
    }
    path = folder / "config.json"
    path.write_text(json.dumps(data), encoding="utf-8")
    return path


async def test_lists_scenes_and_switches_from_the_keyboard():
    said: list[str] = []
    args = obs_link.parse_arguments(["--fake-obs"])
    answers = scripted("y", "2", "2", "99", "nonsense", "4", "", "y")
    results = await obs_link.run(args, answers, said.append)
    output = "\n".join(said)
    assert "1. Starting soon   <- live now" in output
    assert "Gameplay is already live" in output
    assert "Type a number from 1 to 5" in output
    assert results.get("Scenes found") == "5"
    assert results.get("Scenes listed correctly") == "yes"
    assert results.get("Scene switches from the keyboard") == "2"
    assert results.get("Scene switched in OBS") == "yes"
    assert "RESULTS" in output


async def test_reads_the_password_from_obs_settings_and_never_shows_it(tmp_path):
    async with FakeObs(password="hunter2-secret") as fake:
        args = obs_link.parse_arguments(["--obs-settings", str(settings_file(tmp_path, fake))])
        said: list[str] = []
        link = await open_obs(args, _common.Events.SCENES, said.append)
        try:
            assert link.password_read is True
            assert link.client.connected
        finally:
            await link.close()
    assert "hunter2-secret" not in "\n".join(said)


async def test_remote_control_switched_off_gives_the_three_steps(tmp_path):
    async with FakeObs() as fake:
        path = settings_file(tmp_path, fake, server_enabled=False)
        args = obs_link.parse_arguments(["--obs-settings", str(path)])
        with pytest.raises(Stop, match="Enable WebSocket server"):
            await open_obs(args, _common.Events.SCENES, lambda _line: None)


async def test_obs_not_running_is_said_plainly(tmp_path):
    async with FakeObs() as fake:
        path = settings_file(tmp_path, fake)
    args = obs_link.parse_arguments(["--obs-settings", str(path)])
    with pytest.raises(Stop, match="Is OBS open"):
        await open_obs(args, _common.Events.SCENES, lambda _line: None)


async def test_a_refused_password_says_what_to_do(tmp_path):
    async with FakeObs(password="right") as fake:
        path = settings_file(tmp_path, fake, server_password="wrong")
        args = obs_link.parse_arguments(["--obs-settings", str(path)])
        with pytest.raises(Stop, match="refused the password"):
            await open_obs(args, _common.Events.SCENES, lambda _line: None)


async def test_no_obs_settings_anywhere_explains_where_it_looked(monkeypatch, tmp_path):
    monkeypatch.setattr(_common, "find_obs_settings", lambda **_: None)
    args = obs_link.parse_arguments([])
    with pytest.raises(Stop, match="couldn't find OBS's settings"):
        await open_obs(args, _common.Events.SCENES, lambda _line: None)
    args = obs_link.parse_arguments(["--obs-settings", str(tmp_path / "missing.json")])
    with pytest.raises(Stop, match="There is no file"):
        await open_obs(args, _common.Events.SCENES, lambda _line: None)


def test_the_two_numbers_we_report():
    taps = [float(ms) for ms in range(1, 51)]  # 1 ms to 50 ms
    assert middle(taps) == 25.5
    assert slow_end(taps) == 48.0  # the 3rd slowest of 50
    assert slow_end([7.0]) == 7.0


def test_results_are_plain_lines(capsys):
    results = _common.Results("test 0: example")
    results.add("Scenes found", 5)
    results.show(save=False)
    shown = capsys.readouterr().out
    assert f"{APP_NAME}, stage 1, test 0: example" in shown
    assert "Scenes found: 5" in shown
    assert results.get("Scenes found") == "5"
    assert results.get("Nothing") is None


def test_memory_and_cpu_can_be_measured_here():
    assert _common.memory_mb() > 1
    assert _common.Effort().cpu_percent() >= 0
