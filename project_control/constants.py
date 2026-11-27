"""App-wide fixed values, in one place.

Values that belong to one protocol or one module (OBS's message codes, Windows message
numbers, Mic Guard's arithmetic) stay next to the code that uses them. What lives here
is what someone tuning the app as a whole would look for. Some can be overridden from
the environment: see config.py.
"""

from pathlib import Path

# Networking
PHONE_PORT = 8765  # the first port tried for the phone page and the app window
PORT_TRIES = 10  # ports tried after it, if it is taken
OBS_PORT = 4455  # OBS's own default for its remote control
OBS_PASSWORD_FILE = "obs-password.txt"  # typed on Check connection, kept on this laptop
OBS_RETRY_SECONDS = 3.0  # how often to look for OBS again after it closes

# The download website: Settings › Updates asks it for version.json, only when turned on
WEBSITE = "https://krez-control.netlify.app"

# Pairing by typed code
PAIR_CODE_SECONDS = 300  # a code works for 5 minutes...
PAIR_CODE_MAX_WRONG = 10  # ...and stops after 10 wrong tries

# Mic Guard's "Check my mic"
MIC_CHECK_SECONDS = 5.0  # each step: quiet, then talking

# The app window (Edge in app mode)
WINDOW_SIZE = "1100,700"  # fits a 1366x768 laptop screen with the taskbar

# Where the pages live
PACKAGE = Path(__file__).resolve().parent
UI_FILES = PACKAGE / "ui"
PHONE_FILES = UI_FILES / "phone"  # the phone page (also served to the OBS panel)
DESKTOP_FILES = UI_FILES / "desktop"  # the laptop app window

# Files the phone page may load: address -> (file in PHONE_FILES, content type)
PHONE_PAGES = {
    "/": ("index.html", "text/html"),
    "/app.js": ("app.js", "text/javascript"),
    "/sign.js": ("sign.js", "text/javascript"),
    "/keys.js": ("keys.js", "text/javascript"),
    "/app.css": ("app.css", "text/css"),
    "/design.css": ("design.css", "text/css"),
    "/logo.svg": ("logo.svg", "image/svg+xml"),
    "/dock.js": ("dock.js", "text/javascript"),
    "/lang.js": ("lang.js", "text/javascript"),
    "/icons.js": ("icons.js", "text/javascript"),
    "/icon-192.png": ("icon-192.png", "image/png"),  # the home-screen icon
}
