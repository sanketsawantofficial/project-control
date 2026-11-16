"""Find OBS's own remote-control settings on this computer.

OBS keeps the port and password of its WebSocket server in a small file. Reading it
means the streamer never has to copy a password by hand. We only ever read these
files; we never change them.
"""

import configparser
import json
import os
from collections.abc import Iterable, Mapping
from dataclasses import dataclass
from pathlib import Path

DEFAULT_PORT = 4455
JSON_FILE = Path("plugin_config") / "obs-websocket" / "config.json"
LEGACY_FILE = Path("global.ini")
LEGACY_SECTION = "OBSWebSocket"


@dataclass(frozen=True)
class ObsRemoteSettings:
    """What OBS's settings file says about its WebSocket server."""

    source: Path
    enabled: bool
    port: int
    auth_required: bool
    password: str

    def __repr__(self) -> str:  # never let the password reach a log or a screen
        shown = "***" if self.password else ""
        return (
            f"ObsRemoteSettings(source={str(self.source)!r}, enabled={self.enabled}, "
            f"port={self.port}, auth_required={self.auth_required}, password={shown!r})"
        )


def obs_folders(env: Mapping[str, str] | None = None, home: Path | None = None) -> list[Path]:
    """Every folder OBS may keep its settings in, most likely first."""
    env = os.environ if env is None else env
    home = Path.home() if home is None else home
    folders: list[Path] = []
    if env.get("APPDATA"):  # the normal installer and Steam
        folders.append(Path(env["APPDATA"]) / "obs-studio")
    if env.get("LOCALAPPDATA"):  # the Microsoft Store version keeps a private copy
        packages = Path(env["LOCALAPPDATA"]) / "Packages"
        if packages.is_dir():
            for package in sorted(packages.glob("OBSProject.OBSStudio_*")):
                folders.append(package / "LocalCache" / "Roaming" / "obs-studio")
    if env.get("XDG_CONFIG_HOME"):
        folders.append(Path(env["XDG_CONFIG_HOME"]) / "obs-studio")
    folders += [
        home / ".config" / "obs-studio",
        home / ".var" / "app" / "com.obsproject.Studio" / "config" / "obs-studio",
        home / "Library" / "Application Support" / "obs-studio",
    ]
    return list(dict.fromkeys(folders))


def read_settings_file(path: Path) -> ObsRemoteSettings | None:
    """Read one settings file, new style (JSON) or old style (global.ini). None if unusable."""
    try:
        text = path.read_text(encoding="utf-8-sig")
    except (OSError, UnicodeDecodeError):
        return None
    if path.suffix.lower() == ".json":
        try:
            data = json.loads(text)
        except json.JSONDecodeError:
            return None
        if not isinstance(data, dict):
            return None
        return ObsRemoteSettings(
            source=path,
            enabled=bool(data.get("server_enabled", False)),
            port=_port(data.get("server_port")),
            auth_required=bool(data.get("auth_required", True)),
            password=str(data.get("server_password") or ""),
        )
    parser = configparser.ConfigParser(interpolation=None, strict=False)
    parser.optionxform = str  # keep OBS's capital letters in key names
    try:
        parser.read_string(text)
    except configparser.Error:
        return None
    if not parser.has_section(LEGACY_SECTION):
        return None
    section = parser[LEGACY_SECTION]
    return ObsRemoteSettings(
        source=path,
        enabled=section.get("ServerEnabled", "false").strip().lower() == "true",
        port=_port(section.get("ServerPort")),
        auth_required=section.get("AuthRequired", "true").strip().lower() == "true",
        password=section.get("ServerPassword", ""),
    )


def find_obs_settings(
    env: Mapping[str, str] | None = None,
    home: Path | None = None,
    extra_files: Iterable[Path] = (),
) -> ObsRemoteSettings | None:
    """The first usable settings file. Files in extra_files are tried first."""
    candidates = list(extra_files)
    for folder in obs_folders(env, home):
        candidates += [folder / JSON_FILE, folder / LEGACY_FILE]
    for path in candidates:
        if path.is_file():
            settings = read_settings_file(path)
            if settings is not None:
                return settings
    return None


def _port(value: object) -> int:
    try:
        port = int(str(value))
    except (TypeError, ValueError):
        return DEFAULT_PORT
    return port if 0 < port < 65536 else DEFAULT_PORT
