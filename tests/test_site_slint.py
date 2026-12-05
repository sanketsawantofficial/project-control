"""Slint's Royalty-free licence (section 2(b)) is met by its badge on the download page.

The PC app shows no Slint notice of its own, so the badge must stay on the page the app
is downloaded from, be Slint's own image, and link to the licences page that names Slint.
"""

import hashlib
import struct
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BADGE = ROOT / "site/public/img/made-with-slint.png"
# Slint's MadeWithSlint-logo-whitebg.png (github.com/slint-ui/slint, logo/), unchanged
BADGE_SHA256 = "6edb9b815f94ff9065edbf062a4d1756d43eb3778f94310315259e413260bab6"


def test_the_badge_is_slints_own_image():
    data = BADGE.read_bytes()
    assert data[:8] == b"\x89PNG\r\n\x1a\n"
    assert struct.unpack(">II", data[16:24]) == (424, 194)
    assert hashlib.sha256(data).hexdigest() == BADGE_SHA256


def test_the_download_page_shows_the_badge_linked_to_the_licences():
    page = (ROOT / "site/src/pages/index.astro").read_text(encoding="utf-8")
    assert 'href="licenses.html#slint"' in page
    assert 'src="img/made-with-slint.png" alt="Made with Slint"' in page


def test_the_licences_page_names_slint_and_its_licence():
    text = (ROOT / "site/src/legal/licenses.md").read_text(encoding="utf-8")
    assert '<h2 id="slint">' in text
    assert "img/made-with-slint.png" in text
    assert "Slint Royalty-free Licence 2.0" in text


def test_the_app_no_longer_carries_the_notice():
    about = (ROOT / "pc/app/ui/about.slint").read_text(encoding="utf-8")
    assert "AboutSlint" not in about
