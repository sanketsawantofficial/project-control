"""Finding OBS's own remote-control settings."""

import json
from pathlib import Path

from project_control.obs.find import find_obs_settings, obs_folders, read_settings_file

NEW_STYLE = {
    "alerts_enabled": False,
    "auth_required": True,
    "first_load": False,
    "server_enabled": True,
    "server_password": "kY7%abc=#;xyz",
    "server_port": 4460,
}

OLD_STYLE = """﻿[General]
Pre19Defaults=false

[OBSWebSocket]
FirstLoad=false
ServerEnabled=true
ServerPort=4455
AlertsEnabled=false
AuthRequired=true
ServerPassword=kY7%abc=#;xyz
"""


def write_new_style(folder: Path, **changes) -> Path:
    path = folder / "plugin_config" / "obs-websocket" / "config.json"
    path.parent.mkdir(parents=True)
    path.write_text(json.dumps({**NEW_STYLE, **changes}), encoding="utf-8")
    return path


def test_reads_the_new_style_file(tmp_path):
    settings = read_settings_file(write_new_style(tmp_path))
    assert settings.enabled is True
    assert settings.port == 4460
    assert settings.auth_required is True
    assert settings.password == "kY7%abc=#;xyz"


def test_reads_the_old_style_file_with_awkward_password_characters(tmp_path):
    path = tmp_path / "global.ini"
    path.write_text(OLD_STYLE, encoding="utf-8")
    settings = read_settings_file(path)
    assert settings.enabled is True
    assert settings.port == 4455
    assert settings.password == "kY7%abc=#;xyz"


def test_remote_control_switched_off_is_noticed(tmp_path):
    settings = read_settings_file(write_new_style(tmp_path, server_enabled=False))
    assert settings.enabled is False


def test_broken_or_unrelated_files_are_ignored(tmp_path):
    broken = tmp_path / "config.json"
    broken.write_text("{not json", encoding="utf-8")
    unrelated = tmp_path / "global.ini"
    unrelated.write_text("[General]\nName=value\n", encoding="utf-8")
    assert read_settings_file(broken) is None
    assert read_settings_file(unrelated) is None
    assert read_settings_file(tmp_path / "missing.json") is None


def test_a_nonsense_port_falls_back_to_the_default(tmp_path):
    assert read_settings_file(write_new_style(tmp_path, server_port="abc")).port == 4455


def test_finds_the_file_under_appdata(tmp_path):
    appdata = tmp_path / "AppData" / "Roaming"
    expected = write_new_style(appdata / "obs-studio")
    settings = find_obs_settings(env={"APPDATA": str(appdata)}, home=tmp_path / "nobody")
    assert settings.source == expected


def test_new_style_wins_over_old_style(tmp_path):
    appdata = tmp_path / "Roaming"
    write_new_style(appdata / "obs-studio", server_port=5000)
    (appdata / "obs-studio" / "global.ini").write_text(OLD_STYLE, encoding="utf-8")
    assert find_obs_settings(env={"APPDATA": str(appdata)}, home=tmp_path).port == 5000


def test_finds_the_microsoft_store_version(tmp_path):
    local = tmp_path / "Local"
    package = local / "Packages" / "OBSProject.OBSStudio_abc123" / "LocalCache" / "Roaming"
    expected = write_new_style(package / "obs-studio")
    env = {"APPDATA": str(tmp_path / "Roaming"), "LOCALAPPDATA": str(local)}
    assert find_obs_settings(env=env, home=tmp_path / "nobody").source == expected


def test_a_file_named_by_hand_is_tried_first(tmp_path):
    appdata = tmp_path / "Roaming"
    write_new_style(appdata / "obs-studio", server_port=5000)
    portable = write_new_style(tmp_path / "portable", server_port=6000)
    settings = find_obs_settings(
        env={"APPDATA": str(appdata)}, home=tmp_path, extra_files=[portable]
    )
    assert settings.port == 6000


def test_nothing_found_is_none_not_an_error(tmp_path):
    assert find_obs_settings(env={}, home=tmp_path) is None
    assert obs_folders(env={}, home=tmp_path)  # still lists where it would look


def test_the_password_never_shows_when_printed(tmp_path):
    settings = read_settings_file(write_new_style(tmp_path))
    assert "kY7" not in repr(settings)
    assert "kY7" not in str(settings)
