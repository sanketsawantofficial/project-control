"""Build the Windows download: one zip, unzip and double-click "Start".

Inside: Python's official embeddable package (PSF licence), the app, its packages, and
two Start files. No installer and no packing tool, so nothing GPL goes in. Run on
Windows with the same Python version that should ship (GitHub Actions does this):

    python scripts/build_windows.py

Tests run it on Linux with --python-zip (a stand-in) and --skip-packages.
"""

import argparse
import os
import platform
import re
import shutil
import subprocess
import sys
import urllib.request
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT))

from project_control import APP_NAME, __version__  # noqa: E402
from project_control.system.icon import write_ico  # noqa: E402

EMBED_URL = "https://www.python.org/ftp/python/{v}/python-{v}-embed-amd64.zip"
# Published as source only on PyPI; needed by pywebview (the app's own window). MIT.
SOURCE_ONLY = ("proxy_tools==0.1.0",)


def slug() -> str:
    return re.sub(r"[^A-Za-z0-9]+", "-", APP_NAME).strip("-")


def cmd_file(*lines: str) -> bytes:
    """Windows batch files want CRLF line ends."""
    return ("\r\n".join(lines) + "\r\n").encode("ascii", "replace")


def fetch_python(cache: Path) -> Path:
    version = platform.python_version()
    target = cache / f"python-{version}-embed-amd64.zip"
    if not target.exists():
        cache.mkdir(parents=True, exist_ok=True)
        print(f"Downloading Python {version} for Windows")
        urllib.request.urlretrieve(EMBED_URL.format(v=version), target)
    return target


def exe_name() -> str:
    """The app's own program file: Task Manager and the taskbar show its name and icon."""
    return f"{APP_NAME}.exe"


def own_exe(python_dir: Path, icon: Path) -> Path:
    """A copy of pythonw.exe (no console window) under the app's name. With rcedit (MIT,
    a build tool only: the RCEDIT variable points at it), it also carries the app's icon
    and name, so Task Manager lists the app, not "Python"."""
    target = python_dir / exe_name()
    shutil.copyfile(python_dir / "pythonw.exe", target)
    rcedit = os.environ.get("RCEDIT", "")
    if rcedit and Path(rcedit).is_file():
        numbers = ".".join((re.findall(r"\d+", __version__) + ["0"] * 4)[:4])
        subprocess.run(
            [
                rcedit,
                str(target),
                "--set-icon",
                str(icon),
                "--set-version-string",
                "FileDescription",
                APP_NAME,
                "--set-version-string",
                "ProductName",
                APP_NAME,
                "--set-version-string",
                "CompanyName",
                APP_NAME,
                "--set-version-string",
                "InternalName",
                APP_NAME,
                "--set-version-string",
                "OriginalFilename",
                exe_name(),
                "--set-file-version",
                numbers,
                "--set-product-version",
                numbers,
            ],
            check=True,
        )
    return target


def set_paths(python_dir: Path) -> Path:
    """Point the embedded Python at our app and packages (its ._pth file decides sys.path)."""
    found = sorted(python_dir.glob("python3*._pth"))
    if not found:
        raise SystemExit("No ._pth file in the Python package; is it the embeddable one?")
    pth = found[0]
    lines = [line for line in pth.read_text(encoding="utf-8").splitlines() if line.strip()]
    for extra in ("..\\app", "..\\app\\packages"):
        if extra not in lines:
            lines.insert(2, extra)
    pth.write_text("\r\n".join(lines) + "\r\n", encoding="utf-8")
    return pth


def build(python_zip: Path, out: Path, *, skip_packages: bool = False) -> Path:
    work = out / "build"
    folder = work / APP_NAME
    if work.exists():
        shutil.rmtree(work)
    python_dir = folder / "python"
    python_dir.mkdir(parents=True)
    with zipfile.ZipFile(python_zip) as embedded:
        embedded.extractall(python_dir)
    set_paths(python_dir)
    write_ico(folder / "icon.ico")
    own_exe(python_dir, folder / "icon.ico")

    app_dir = folder / "app"
    shutil.copytree(
        ROOT / "project_control",
        app_dir / "project_control",
        ignore=shutil.ignore_patterns("__pycache__", "*.pyc"),
    )
    if not skip_packages:
        # Ready-made packages only. The one package published as source alone (see
        # SOURCE_ONLY) is turned into one first, from that exact version.
        wheels = out / "cache" / "wheels"
        subprocess.run(
            [
                sys.executable,
                "-m",
                "pip",
                "wheel",
                "--disable-pip-version-check",
                "--no-deps",
                "--wheel-dir",
                str(wheels),
                *SOURCE_ONLY,
            ],
            check=True,
        )
        subprocess.run(
            [
                sys.executable,
                "-m",
                "pip",
                "install",
                "--disable-pip-version-check",
                "--only-binary=:all:",
                "--find-links",
                str(wheels),
                "--target",
                str(app_dir / "packages"),
                "-r",
                str(ROOT / "requirements.txt"),
            ],
            check=True,
        )

    (folder / f"Start {APP_NAME}.cmd").write_bytes(
        cmd_file(
            "@echo off",
            'cd /d "%~dp0"',
            f"title {APP_NAME}",
            '"python\\python.exe" -m project_control %*',
            "echo.",
            "pause",
        )
    )
    (folder / "Try it without OBS.cmd").write_bytes(
        cmd_file(
            "@echo off",
            'cd /d "%~dp0"',
            f"title {APP_NAME} (stand-in OBS)",
            '"python\\python.exe" -m project_control --fake-obs %*',
            "echo.",
            "pause",
        )
    )
    (folder / "Read me.txt").write_bytes(
        cmd_file(
            f"{APP_NAME} {__version__}: a stream controller that works with OBS Studio.",
            "",
            f'1. Double-click "Start {APP_NAME}". Keep its window open while you stream.',
            "2. The app opens in its own window. Press Show QR code and scan it with the phone.",
            '3. No OBS at hand? Double-click "Try it without OBS".',
            "",
            "Windows may warn that the file is from the internet. This test build isn't",
            'signed yet: choose "More info", then "Run anyway".',
            "",
            "If this app stops, OBS and your stream carry on.",
            "Licences: python\\LICENSE.txt and each package's folder in app\\packages.",
        )
    )

    out.mkdir(parents=True, exist_ok=True)
    target = out / f"{slug()}-windows-{__version__}.zip"
    if target.exists():
        target.unlink()
    with zipfile.ZipFile(target, "w", zipfile.ZIP_DEFLATED) as package:
        for path in sorted(folder.rglob("*")):
            if path.is_file():
                package.write(path, path.relative_to(work))
    print(f"Built {target}")
    return target


def main(argv: list[str] | None = None) -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--python-zip", type=Path, help="an embeddable Python zip already here")
    parser.add_argument("--out", type=Path, default=ROOT / "dist")
    parser.add_argument("--skip-packages", action="store_true", help="for tests only")
    args = parser.parse_args(argv)
    python_zip = args.python_zip or fetch_python(args.out / "cache")
    build(python_zip, args.out, skip_packages=args.skip_packages)


if __name__ == "__main__":
    main()
