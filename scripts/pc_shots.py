"""Pictures of the PC app's window for the owner's Studio (docs/design/pc/).

Runs the app's picture tool (pc/app/examples/shots.rs: the real engine against a
stand-in OBS and a stand-in phone, drawn without a screen) and keeps the states worth
looking at, as JPEG files. Needs Rust and ImageMagick's `convert`.

    python scripts/pc_shots.py
"""

import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "docs" / "design" / "pc"
# The pictures the Studio shows, in order: file name, then what it shows
KEEP = {
    "home-check": "Home, off air: the check finds two things",
    "home-go-live": "Home: Go live with things to check",
    "close-ask": "Closing the window: Keep running or Quit",
    "routines": "Routines: When this happens, do these steps",
    "home-live": "Home, live: the figures come from OBS",
    "home-no-obs": "Home: OBS is closed",
    "home-small": "Home in a small window",
    "palette": "Ctrl+K: the command palette",
    "after": "After the stream: marks as chapters, clips and Mic Guard catches",
    "deck": "Deck: the keys as the phones show them, while live",
    "deck-favourites": "Deck, off air: Put your favourites first?",
    "deck-small": "Deck in a 960 x 600 window",
    "deck-large": "Deck on a 1920 x 1080 screen",
    "deck-edit": "Deck: editing a key",
    "deck-library": "Deck: picking what a key does",
    "deck-steps": "Deck: a key with two steps",
    "deck-folder": "Deck: inside a folder key",
    "deck-find": "Deck: Find a key",
    "look-daylight": "Daylight, the light look: Home",
    "look-daylight-deck": "Daylight: the Deck page",
    "look-neon-coast": "Neon Coast, the special look: Home",
    "look-neon-coast-deck": "Neon Coast: the Deck page",
    "deck-tabs": "Deck, editing: Sounds moved among the pages with ‹ and ›",
    "phones-pair": "Phones: adding a phone with the QR code",
    "phones-question": "Phones: pairing without the camera, by matching numbers",
    "phones-two": "Phones: two paired phones",
    "settings": "Settings: profile, OBS and Panic",
    "settings-all": "Settings: every section, with the mic's level live",
    "sounds": "Sounds: the person's own sound board",
    "about": "About",
    "first-run": "First run: the welcome",
}


def main() -> int:
    convert = shutil.which("convert") or shutil.which("magick")
    if convert is None:
        print("ImageMagick's convert is needed to make the JPEG files.")
        return 1
    with tempfile.TemporaryDirectory() as folder:
        subprocess.run(
            ["cargo", "run", "-q", "-p", "deck-app", "--example", "shots", "--", folder],
            cwd=ROOT / "pc",
            check=True,
        )
        OUT.mkdir(parents=True, exist_ok=True)
        for old in OUT.glob("*.jpg"):
            old.unlink()
        for name in KEEP:
            source = Path(folder) / f"{name}.png"
            target = OUT / f"{name}.jpg"
            subprocess.run([convert, str(source), "-quality", "84", str(target)], check=True)
            print(target.relative_to(ROOT))
    return 0


if __name__ == "__main__":
    sys.exit(main())
