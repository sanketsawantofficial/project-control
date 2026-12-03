"""Checks that keep the plan documents honest with each other.

Until the code exists, the plan is the product. These tests guard it: links that lead
nowhere, sums that don't add up, words we promised not to use, and packages without a
licence row all fail here.
"""

import csv
import os
import re
from collections.abc import Iterator
from fnmatch import fnmatch
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parent.parent
DOCS = ROOT / "docs"


# What builds write or download (gitignored), never what anyone types: the Python
# app's builds, the PC app's target/, the phone app's build/, the website's node_modules/
# and dist/, and the current website's public/.
BUILD_FOLDERS = {"build", "dist", "node_modules", "target"}
# Made by the builds (gitignored), never written by hand
BUILT_PATHS = {
    ROOT / "website" / "public",
    ROOT / "site" / "public" / "s",
    ROOT / "site" / "public" / "downloads",
}


def _ours(pattern: str) -> Iterator[Path]:
    """Our files that match a pattern, skipping hidden folders (.git, .venv) and builds."""
    for folder, subfolders, names in os.walk(ROOT):
        subfolders[:] = [
            name
            for name in subfolders
            if not name.startswith(".")
            and name not in BUILD_FOLDERS
            and Path(folder, name) not in BUILT_PATHS
        ]
        yield from (Path(folder, name) for name in names if fnmatch(name, pattern))


# website/docs/ are pages of the built website: their links point at the built site and
# are checked there (tests/test_website.py).
# The website's own pages link as built pages (docs/x.html), not as files here
SITE_PAGES = (
    ROOT / "website" / "docs",
    ROOT / "site" / "src" / "docs",
    ROOT / "site" / "src" / "legal",
)
MARKDOWN_FILES = sorted(p for p in _ours("*.md") if p.parent not in SITE_PAGES)
MARKDOWN_IDS = [str(p.relative_to(ROOT)) for p in MARKDOWN_FILES]

FENCED_CODE = re.compile(r"```.*?```", re.DOTALL)
LINK = re.compile(r"\[[^\]]*\]\(([^)\s]+)\)")
HEADING = re.compile(r"^#+\s+(.*)$", re.MULTILINE)


def _prose(path: Path) -> str:
    """The file's text without fenced code blocks."""
    return FENCED_CODE.sub("", path.read_text(encoding="utf-8"))


def _anchor(heading: str) -> str:
    """The link anchor GitHub gives a heading."""
    kept = re.sub(r"[^\w\s-]", "", heading.strip().lower())
    return re.sub(r"\s", "-", kept)


def _table_rows(text: str) -> list[list[str]]:
    """Cells of every markdown table row, without the divider rows."""
    rows = []
    for line in text.splitlines():
        if line.startswith("|") and not re.fullmatch(r"[|\s:-]+", line):
            rows.append([cell.strip() for cell in line.strip().strip("|").split("|")])
    return rows


def _timeline() -> tuple[list[dict[str, str]], dict[str, str]]:
    with (DOCS / "timeline.csv").open(encoding="utf-8", newline="") as f:
        rows = list(csv.DictReader(f))
    return rows[:-1], rows[-1]


def _section(text: str, start: str, end: str | None = None) -> str:
    begin = text.index(start)
    stop = text.index(end, begin) if end else len(text)
    return text[begin:stop]


# Links


@pytest.mark.parametrize("path", MARKDOWN_FILES, ids=MARKDOWN_IDS)
def test_links_lead_somewhere(path: Path):
    for target in LINK.findall(_prose(path)):
        if target.startswith(("http://", "https://", "mailto:")):
            continue
        file_part, _, anchor = target.partition("#")
        linked = (path.parent / file_part).resolve() if file_part else path
        assert linked.exists(), f"{path.name} links to {target}, which doesn't exist"
        if anchor and linked.suffix == ".md":
            anchors = {_anchor(h) for h in HEADING.findall(_prose(linked))}
            assert anchor in anchors, f"{path.name} links to a missing heading: {target}"


def test_every_screenshot_is_listed():
    listing = (DOCS / "design" / "README.md").read_text(encoding="utf-8")
    for image in sorted((DOCS / "design").glob("*.png")):
        assert image.name in listing, f"{image.name} is missing from docs/design/README.md"


# The timeline


def test_timeline_adds_up():
    stages, total = _timeline()
    assert total["Stage"] == "Total"
    done_by = 0
    for stage in stages:
        low, likely, high = (int(stage[c]) for c in ("Min days", "Likely days", "Max days"))
        assert low <= likely <= high, f"{stage['Stage']}: min, likely and max are out of order"
        done_by += likely
        assert int(stage["Done by day"]) == done_by, f"{stage['Stage']}: wrong running total"
    for column in ("Likely days", "Min days", "Max days"):
        assert int(total[column]) == sum(int(s[column]) for s in stages), f"Total of {column}"


def test_roadmap_table_matches_the_timeline():
    stages, _ = _timeline()
    roadmap = (DOCS / "roadmap.md").read_text(encoding="utf-8")
    in_roadmap = {
        row[0]: (int(row[2]), int(re.match(r"\d+", row[3]).group()))
        for row in _table_rows(roadmap)
        if re.match(r"\d+\. ", row[0])
    }
    in_timeline = {s["Stage"]: (int(s["Likely days"]), int(s["Done by day"])) for s in stages}
    assert in_roadmap == in_timeline


def test_roadmap_headline_matches_the_timeline():
    _, total = _timeline()
    roadmap = (DOCS / "roadmap.md").read_text(encoding="utf-8")
    headline = re.search(r"\*\*(\d+) working days.*?\((\d+)–(\d+)\)", roadmap)
    assert headline, "roadmap.md no longer states the total and its range"
    assert headline.groups() == (total["Likely days"], total["Min days"], total["Max days"])


def test_readme_counts_the_stages_correctly():
    stages, _ = _timeline()
    readme = (ROOT / "README.md").read_text(encoding="utf-8")
    counted = re.search(r"stage 1 of (\d+)", readme, re.IGNORECASE)
    assert counted, "README.md no longer says how many stages there are"
    assert int(counted.group(1)) == len(stages)


# Words we don't use (docs/brand.md)


@pytest.mark.parametrize("path", MARKDOWN_FILES, ids=MARKDOWN_IDS)
def test_we_do_not_borrow_other_brands(path: Path):
    for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), start=1):
        where = f"{path.relative_to(ROOT)}:{number}"
        if re.search(r"stream[ -]deck", line, re.IGNORECASE):
            assert re.search(r"Elgato|Corsair", line), (
                f'{where} says "stream deck" without naming Elgato or Corsair. '
                'Our product is a "stream controller".'
            )
        if re.search(r"co-?pilot", line, re.IGNORECASE):
            assert "Microsoft" in line, f'{where} calls something a "co-pilot". Say "safety net".'


# Licences


def _packages(requirements: Path) -> list[str]:
    names = []
    for line in requirements.read_text(encoding="utf-8").splitlines():
        line = line.split("#")[0].strip()
        if line and not line.startswith("-"):
            names.append(re.split(r"[<>=!~;\s\[]", line)[0].lower())
    return names


def test_every_package_has_a_licence_row():
    checklist = (DOCS / "legal-checklist.md").read_text(encoding="utf-8")
    allowed_table = _section(checklist, "## Third-party licences", "Not allowed without")
    allowed = {row[0].lower() for row in _table_rows(allowed_table)}
    for package in _packages(ROOT / "requirements.txt"):
        assert package in allowed, (
            f"{package} is in requirements.txt but has no row in docs/legal-checklist.md. "
            "Check its licence first."
        )


def test_no_package_we_ruled_out():
    checklist = (DOCS / "legal-checklist.md").read_text(encoding="utf-8")
    ruled_out = {row[0].lower() for row in _table_rows(_section(checklist, "Not allowed without"))}
    assert ruled_out, "the list of ruled-out packages has gone missing"
    for package in _packages(ROOT / "requirements.txt"):
        assert package not in ruled_out, f"{package} was ruled out in docs/legal-checklist.md"


# The product name


# The current app (Python, the phone page) and the new apps (docs/rebuild.md): Rust and
# Slint, Kotlin and its Android files, TypeScript and Astro.
CODE_FILES = (
    *("*.py", "*.html", "*.js", "*.css"),
    *("*.rs", "*.slint", "*.kt", "*.kts", "*.xml", "*.astro", "*.ts", "*.mjs"),
)


def test_the_product_name_is_written_in_one_place_only():
    """Renaming the product must stay a one-line change (see CLAUDE.md)."""
    from project_control import APP_NAME

    home = ROOT / "project_control" / "__init__.py"
    code = [path for pattern in CODE_FILES for path in _ours(pattern) if path != home]
    assert code, "found no code to check"
    for path in code:
        text = path.read_text(encoding="utf-8")
        assert APP_NAME not in text, (
            f"{path.relative_to(ROOT)} spells out the product name. "
            "Import APP_NAME from project_control instead."
        )
