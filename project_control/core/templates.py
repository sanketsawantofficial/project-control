"""The catalogue of starting decks: one JSON file per kind of use in project_control/templates/.

A template is a name, a sentence, an icon, the apps that hint at it, and its pages of
keys. Adding a new kind of user (studying, music making, ...) is adding one file: every
template is checked exactly like the settings file, so a bad one fails the tests, never
the app.
"""

from __future__ import annotations

import json
from dataclasses import dataclass
from functools import lru_cache
from pathlib import Path
from typing import Any

from project_control.core.settings import Key, Page, Profile, SettingsError, parse_bar, parse_pages

FOLDER = Path(__file__).resolve().parent.parent / "templates"


@dataclass(frozen=True)
class Template:
    id: str
    name: str
    icon: str
    description: str
    order: int
    apps: tuple[str, ...]  # program names that suggest this template (lowercase)
    pages: tuple[Page, ...]
    from_obs: bool = False  # built from the person's own OBS scenes when OBS is open
    repeatable: bool = False  # can be added again ("My deck 2"); others are added once
    bar: tuple[Key, ...] = ()  # pinned to the phone's bottom bar
    show_bar: bool | None = None  # the bottom bar on this deck (None: decided by the deck)
    camera: bool = False  # with OBS open, a Cam key for the person's own camera is added

    def summary(self) -> dict[str, Any]:
        keys = sum(len(page.keys) for page in self.pages)
        return {
            "id": self.id,
            "name": self.name,
            "icon": self.icon,
            "description": self.description,
            "pages": len(self.pages),
            "keys": keys,
            "fromObs": self.from_obs,
            "repeatable": self.repeatable,
            "apps": list(self.apps),  # suggested when the deck may switch by itself
        }

    def profile(self, name: str | None = None) -> Profile:
        return Profile(name or self.name, self.pages, bar=self.bar, show_bar=self.show_bar)


def load_template(path: Path) -> Template:
    data = json.loads(path.read_text(encoding="utf-8"))
    problems: list[str] = []
    pages = parse_pages(data.get("pages"), problems, f"{path.name}.pages")
    bar = parse_bar(data.get("bar", []), problems, f"{path.name}.bar")
    if problems:
        raise SettingsError(problems)
    return Template(
        id=str(data["id"]),
        name=str(data["name"]),
        icon=str(data.get("icon", "app")),
        description=str(data.get("description", "")),
        order=int(data.get("order", 99)),
        apps=tuple(str(app).lower() for app in data.get("apps", [])),
        pages=pages,
        from_obs=bool(data.get("fromObs", False)),
        repeatable=bool(data.get("repeatable", False)),
        bar=bar,
        show_bar=data.get("showBar") if isinstance(data.get("showBar"), bool) else None,
        camera=bool(data.get("camera", False)),
    )


def catalogue(folder: Path = FOLDER) -> list[Template]:
    """Every template, in the order the chooser shows them."""
    return list(_read_all(folder))


@lru_cache(maxsize=4)
def _read_all(folder: Path) -> tuple[Template, ...]:
    """The files are part of the app and never change while it runs: read them once."""
    templates = [load_template(path) for path in sorted(folder.glob("*.json"))]
    return tuple(sorted(templates, key=lambda template: (template.order, template.name)))


def by_id(template_id: str, folder: Path = FOLDER) -> Template | None:
    return next((t for t in catalogue(folder) if t.id == template_id), None)


def suggested(templates: list[Template], running: set[str]) -> list[str]:
    """Templates whose apps are running on this laptop (program names, lowercase)."""
    return [t.id for t in templates if any(app in running for app in t.apps)]
