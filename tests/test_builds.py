"""The download builds, checked on Linux with stand-ins for what only CI downloads."""

import zipfile
from pathlib import Path

from project_control import APP_NAME, __version__
from scripts import build_windows


def fake_embeddable(path: Path) -> Path:
    with zipfile.ZipFile(path, "w") as z:
        z.writestr("python.exe", b"MZ")
        z.writestr("pythonw.exe", b"MZw")
        z.writestr(
            "python313._pth",
            "python313.zip\r\n.\r\n\r\n# Uncomment to run site.main()\r\n#import site\r\n",
        )
        z.writestr("LICENSE.txt", "PSF")
    return path


def test_the_windows_zip_has_everything_to_start(tmp_path: Path):
    target = build_windows.build(
        fake_embeddable(tmp_path / "embed.zip"), tmp_path / "dist", skip_packages=True
    )
    assert target.name == f"{build_windows.slug()}-windows-{__version__}.zip"
    with zipfile.ZipFile(target) as z:
        names = set(z.namelist())
        top = f"{APP_NAME}/"
        assert top + "python/python.exe" in names
        assert top + f"python/{APP_NAME}.exe" in names  # the app's own program file
        assert z.read(top + f"python/{APP_NAME}.exe") == b"MZw"  # windowless, like pythonw
        assert top + "app/project_control/__main__.py" in names
        assert top + "app/project_control/ui/phone/app.js" in names
        assert top + f"Start {APP_NAME}.cmd" in names
        assert top + "Try it without OBS.cmd" in names
        assert top + "icon.ico" in names
        assert not any("__pycache__" in n for n in names)
        pth = z.read(top + "python/python313._pth").decode()
        start = z.read(top + f"Start {APP_NAME}.cmd")
    assert "..\\app\r\n" in pth and "..\\app\\packages\r\n" in pth
    assert pth.startswith("python313.zip\r\n.\r\n")
    assert b"\r\n" in start and b"-m project_control" in start


def test_the_build_name_never_hard_codes_the_product():
    assert build_windows.slug() == "-".join(APP_NAME.split())
