"""Make it yours: a key's own colour and icon, chosen on the laptop."""

import pytest

from project_control.core.actions import FakeLaptop
from project_control.core.hub import Hub
from project_control.core.settings import KEY_COLORS, SettingsError, parse


def settings_with(key: dict):
    page = {"name": "Main", "keys": [key]}
    return parse({"version": 2, "profiles": [{"name": "Streaming", "pages": [page]}]})


def test_a_key_keeps_its_colour_and_icon():
    key = {"label": "Go", "icon": "steps", "color": "purple", "action": {"do": "lock"}}
    settings = settings_with(key)
    assert settings.pages[0].keys[0].color == "purple"
    assert settings.to_dict()["profiles"][0]["pages"][0]["keys"][0] == key
    assert Hub(settings, FakeLaptop()).deck_message()["pages"][0]["keys"][0]["color"] == "purple"


def test_a_folder_can_have_a_colour_too():
    folder = {"label": "More", "color": "teal", "folder": [{"name": "More", "keys": []}]}
    assert settings_with(folder).pages[0].keys[0].color == "teal"


@pytest.mark.parametrize("color", ["green", "red", "yellow", "#ff0000", 3, ""])
def test_only_decoration_colours_are_allowed(color):
    key = {"label": "Go", "color": color, "action": {"do": "lock"}}
    if color == "":
        assert settings_with(key).pages[0].keys[0].color == ""
        return
    with pytest.raises(SettingsError) as error:
        settings_with(key)
    assert "color" in str(error.value)


def test_colours_never_mean_on_muted_or_warning():
    # Green, red and yellow say "on", "muted" and "warning" everywhere (docs/brand.md).
    assert not {"green", "red", "yellow"} & set(KEY_COLORS)


def test_the_phone_and_the_app_know_every_colour():
    from pathlib import Path

    ui = Path(__file__).resolve().parent.parent / "project_control" / "ui"
    phone = (ui / "phone" / "app.css").read_text()
    desktop = (ui / "desktop" / "desktop.css").read_text()
    script = (ui / "desktop" / "desktop.js").read_text()
    for color in KEY_COLORS:
        assert f'data-color="{color}"' in phone and f'data-color="{color}"' in desktop
        assert f"'{color}'" in script
