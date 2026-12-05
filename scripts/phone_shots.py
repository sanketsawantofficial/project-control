"""Pictures of the phone app's screens for the website and the help pages.

Draws the app's own Compose screens on this computer (the jvm test
phone/shared/src/jvmTest/.../shots/PhoneShots.kt, with Skia's Linux library) and keeps
them as JPEG files in site/public/img/, under the names the pages use. The small-phone
pictures (360 x 640, each key size) go to docs/design/phone/ for the owner's Studio.
Needs Gradle 9.9.1, Java and ImageMagick's `convert`.

    python scripts/phone_shots.py
"""

import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SITE = ROOT / "site" / "public" / "img"
STUDIO = ROOT / "docs" / "design" / "phone"
GRADLE = (
    "/opt/gradle-9.9.1/bin/gradle"
    if Path("/opt/gradle-9.9.1/bin/gradle").exists()
    else shutil.which("gradle") or "gradle"
)
# The picture the test draws, then the website's file name
FOR_SITE = {
    "phone-deck": "deck",
    "phone-guard": "mic-guard",
    "phone-chat": "chat",
    "phone-panic": "panic",
    "phone-check": "check",
    "phone-list": "list",
    "phone-sounds": "sounds",
    "phone-look": "look",
    "phone-levels": "levels",
    "phone-focus": "focus",
    "phone-plan": "plan",
    "phone-meetings": "meetings",
    "phone-work": "work",
    "phone-vertical": "vertical",
    "phone-hindi": "hindi",
    "phone-preview": "pictures",
}


def jpeg(source: Path, target: Path) -> None:
    subprocess.run(
        ["convert", str(source), "-strip", "-quality", "82", str(target)], check=True
    )


def main() -> int:
    if not shutil.which("convert"):
        print("Needs ImageMagick's convert", file=sys.stderr)
        return 1
    with tempfile.TemporaryDirectory() as folder:
        subprocess.run(
            [
                GRADLE,
                "-q",
                "-p",
                str(ROOT / "phone"),
                ":shared:jvmTest",
                "--tests",
                "*PhoneShots*",
                "--rerun",
                f"-Ddeck.shots={folder}",
            ],
            check=True,
        )
        drawn = Path(folder)
        for name, site_name in FOR_SITE.items():
            jpeg(drawn / f"{name}.png", SITE / f"{site_name}.jpg")
            print(f"site/public/img/{site_name}.jpg")
        STUDIO.mkdir(parents=True, exist_ok=True)
        for picture in sorted(drawn.glob("small-*.png")):
            jpeg(picture, STUDIO / f"{picture.stem}.jpg")
            print(f"docs/design/phone/{picture.stem}.jpg")
    return 0


if __name__ == "__main__":
    sys.exit(main())
