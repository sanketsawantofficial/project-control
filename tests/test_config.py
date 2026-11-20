"""Settings from the environment and the optional .env file."""

from pathlib import Path

import pytest

from project_control.app import parse_args
from project_control.config import load_config, read_env_file
from project_control.constants import PHONE_PORT


def test_nothing_set_means_the_defaults():
    config = load_config(env={}, env_file=None)
    assert config.port == PHONE_PORT and config.data_dir is None
    assert config.log_level == "WARNING" and config.open_window


def test_the_environment_sets_each_value(tmp_path: Path):
    env = {
        "DECK_PORT": "9000",
        "DECK_DATA_DIR": str(tmp_path),
        "DECK_OBS_PORT": "4456",
        "DECK_OBS_PASSWORD": "pw",
        "DECK_LOG_LEVEL": "debug",
        "DECK_OPEN_WINDOW": "0",
        "OTHER": "ignored",
    }
    config = load_config(env=env, env_file=None)
    assert (config.port, config.data_dir, config.obs_port) == (9000, tmp_path, 4456)
    assert (config.obs_password, config.log_level, config.open_window) == ("pw", "DEBUG", False)


def test_a_env_file_fills_gaps_but_the_environment_wins(tmp_path: Path):
    env_file = tmp_path / ".env"
    env_file.write_text('# comment\nDECK_PORT=9100\nDECK_LOG_LEVEL="INFO"\nNOT_OURS=1\n')
    assert read_env_file(env_file) == {"DECK_PORT": "9100", "DECK_LOG_LEVEL": "INFO"}
    config = load_config(env={"DECK_PORT": "9200"}, env_file=env_file)
    assert config.port == 9200 and config.log_level == "INFO"


@pytest.mark.parametrize(
    "env", [{"DECK_PORT": "eighty"}, {"DECK_PORT": "70000"}, {"DECK_LOG_LEVEL": "LOUD"}]
)
def test_a_bad_value_says_which_and_why(env):
    with pytest.raises(ValueError, match="DECK_"):
        load_config(env=env, env_file=None)


def test_command_line_options_win_over_the_environment():
    config = load_config(env={"DECK_PORT": "9000", "DECK_OPEN_WINDOW": "0"}, env_file=None)
    assert parse_args([], config).port == 9000
    assert parse_args([], config).no_browser is True
    assert parse_args(["--port", "9300"], config).port == 9300


def test_the_example_file_lists_every_setting():
    example = (Path(__file__).resolve().parent.parent / ".env.example").read_text()
    for name in (
        "DECK_PORT",
        "DECK_DATA_DIR",
        "DECK_OBS_PORT",
        "DECK_OBS_PASSWORD",
        "DECK_LOG_LEVEL",
        "DECK_OPEN_WINDOW",
    ):
        assert name in example
