"""Settings that come from outside the app: environment variables, with an optional
.env file in the folder you start the app from (handy while developing).

Every name starts with DECK_ and every one is optional. Command-line options win over
these; these win over the defaults in constants.py. The full list, with examples, is
in .env.example at the top of the repository.
"""

from __future__ import annotations

import os
from dataclasses import dataclass
from pathlib import Path

from project_control.constants import PHONE_PORT

PREFIX = "DECK_"
LOG_LEVELS = ("DEBUG", "INFO", "WARNING", "ERROR")


@dataclass(frozen=True)
class Config:
    port: int = PHONE_PORT  # DECK_PORT: first port for the phone page and app window
    data_dir: Path | None = None  # DECK_DATA_DIR: where settings and paired phones live
    obs_port: int | None = None  # DECK_OBS_PORT: OBS's remote-control port, if not found
    obs_password: str = ""  # DECK_OBS_PASSWORD: if it can't be read from OBS
    log_level: str = "WARNING"  # DECK_LOG_LEVEL: DEBUG, INFO, WARNING or ERROR
    open_window: bool = True  # DECK_OPEN_WINDOW=0: don't open the app window at start


def read_env_file(path: Path) -> dict[str, str]:
    """KEY=value lines from a .env file; # starts a comment. Only DECK_ names are kept."""
    found: dict[str, str] = {}
    try:
        lines = path.read_text(encoding="utf-8").splitlines()
    except OSError:
        return found
    for line in lines:
        line = line.strip()
        if not line or line.startswith("#") or "=" not in line:
            continue
        key, _, value = line.partition("=")
        key, value = key.strip(), value.strip().strip('"').strip("'")
        if key.startswith(PREFIX):
            found[key] = value
    return found


def load_config(env: dict[str, str] | None = None, env_file: Path | None = Path(".env")) -> Config:
    """The config from the environment, filling gaps from the .env file."""
    values = dict(read_env_file(env_file)) if env_file is not None else {}
    values.update(
        {k: v for k, v in (os.environ if env is None else env).items() if k.startswith(PREFIX)}
    )

    def number(name: str) -> int | None:
        text = values.get(PREFIX + name, "").strip()
        if not text:
            return None
        if not text.isdigit() or not 0 < int(text) < 65536:
            raise ValueError(f"{PREFIX}{name} must be a port number, not {text!r}")
        return int(text)

    level = values.get(PREFIX + "LOG_LEVEL", "WARNING").strip().upper() or "WARNING"
    if level not in LOG_LEVELS:
        raise ValueError(f"{PREFIX}LOG_LEVEL must be one of {', '.join(LOG_LEVELS)}")
    data_dir = values.get(PREFIX + "DATA_DIR", "").strip()
    return Config(
        port=number("PORT") or PHONE_PORT,
        data_dir=Path(data_dir).expanduser() if data_dir else None,
        obs_port=number("OBS_PORT"),
        obs_password=values.get(PREFIX + "OBS_PASSWORD", ""),
        log_level=level,
        open_window=values.get(PREFIX + "OPEN_WINDOW", "1").strip() not in ("0", "no", "false"),
    )
