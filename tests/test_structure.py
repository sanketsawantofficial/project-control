"""The code's layout stays as docs/code-structure.md describes it."""

import ast
from pathlib import Path

import pytest

PACKAGE = Path(__file__).resolve().parent.parent / "project_control"

# Folders that must not reach "up" into these parts of the app.
NOT_ALLOWED = {
    "core": ("project_control.web", "project_control.system", "project_control.app"),
    "link": ("project_control.web", "project_control.system", "project_control.app"),
    "obs": ("project_control.web", "project_control.system", "project_control.core"),
    "utils": ("project_control.",),
}


def imports_of(path: Path) -> list[str]:
    found = []
    for node in ast.walk(ast.parse(path.read_text(encoding="utf-8"))):
        if isinstance(node, ast.ImportFrom) and node.module:
            found.append(node.module)
        elif isinstance(node, ast.Import):
            found.extend(alias.name for alias in node.names)
    return found


@pytest.mark.parametrize("folder", sorted(NOT_ALLOWED))
def test_imports_only_go_one_way(folder):
    for path in (PACKAGE / folder).rglob("*.py"):
        for module in imports_of(path):
            for banned in NOT_ALLOWED[folder]:
                assert not module.startswith(banned), (
                    f"{path.relative_to(PACKAGE)} imports {module}; see docs/code-structure.md"
                )


def test_every_folder_says_what_it_is_for():
    for init in PACKAGE.rglob("__init__.py"):
        tree = ast.parse(init.read_text(encoding="utf-8"))
        assert ast.get_docstring(tree), f"{init.relative_to(PACKAGE)} needs a one-line docstring"


def test_windows_only_code_is_loaded_only_on_windows():
    for path in PACKAGE.rglob("*.py"):
        if "win" in path.relative_to(PACKAGE).parts:
            continue
        text = path.read_text(encoding="utf-8")
        if "project_control.system.win" in text:
            assert 'sys.platform == "win32"' in text, f"{path.name} loads Windows code unguarded"
