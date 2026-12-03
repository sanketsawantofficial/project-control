"""Every update to main raises the version: at least the last number (0.1.0 -> 0.1.1).

Run by .github/workflows/version.yml on each pull request to main, with the version on
main as its argument. Exits 1, with the reason, if this branch's version isn't higher.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def parse(version: str) -> tuple[int, int, int]:
    found = re.fullmatch(r"(\d+)\.(\d+)\.(\d+)", version.strip())
    if not found:
        raise SystemExit(f"{version!r} isn't a version like 1.2.3")
    return tuple(int(part) for part in found.groups())  # type: ignore[return-value]


def version_in(text: str) -> str:
    """VERSION in product.toml (or __version__ in the Python app's file, on an older main)."""
    found = re.search(r'^(?:VERSION|__version__) = "([^"]+)"', text, re.MULTILINE)
    if not found:
        raise SystemExit("No VERSION in product.toml")
    return found.group(1)


def main(argv: list[str]) -> int:
    on_main = argv[0] if argv else "0.0.0"
    here = version_in((ROOT / "product.toml").read_text(encoding="utf-8"))
    if parse(here) <= parse(on_main):
        print(
            f"The version is {here}, and main already has {on_main}. Raise it in "
            "product.toml: at least the last number for a fix, the middle "
            "one for new features."
        )
        return 1
    print(f"Version {on_main} -> {here}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
