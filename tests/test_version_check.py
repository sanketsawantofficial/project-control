"""Every update to main raises the version (scripts/version_check.py)."""

import tomllib
from pathlib import Path

from scripts import version_check

__version__ = tomllib.loads(
    (Path(__file__).resolve().parent.parent / "product.toml").read_text(encoding="utf-8")
)["VERSION"]


def test_a_higher_version_passes_and_the_same_one_fails(capsys):
    major, minor, patch = version_check.parse(__version__)
    assert version_check.main([f"{major}.{minor}.{max(0, patch - 1)}"]) == (0 if patch else 1)
    assert version_check.main([__version__]) == 1
    assert "Raise it" in capsys.readouterr().out
    assert version_check.main(["0.0.0"]) == 0


def test_versions_compare_as_numbers():
    assert version_check.parse("0.1.10") > version_check.parse("0.1.9")
    assert version_check.parse("1.0.0") > version_check.parse("0.99.99")
