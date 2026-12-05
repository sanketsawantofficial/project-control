# How the code is laid out

**This page describes the first Python app, which left the repo on 3 December 2026.** The apps today are laid out in [rebuild-architecture.md](rebuild-architecture.md) (the parts table) and in CLAUDE.md (Where the code lives). The rules of the road below still hold.

Four products, four folders, nothing shared by accident:

| Folder | What it is | Language |
| --- | --- | --- |
| `project_control/` | The laptop app (the PC app), including the two pages it serves: the phone page and the app window | Python, plus plain HTML/CSS/JS in `ui/` |
| `android/` | The Android app: a thin shell that shows the phone page | Java |
| `website/` | The download website on Netlify | HTML/CSS/JS, built by a Python script |
| `installer/`, `scripts/` | How the Windows downloads are made | Inno Setup, Python |

Tests for all of them are in `tests/`; stage 1 experiments are in `spikes/`.

## The laptop app: `project_control/`

```
project_control/
  __init__.py        APP_NAME, version, data folder name: the only place the name is written
  __main__.py        python -m project_control
  app.py             starts everything: settings, server, OBS connection, tray, window
  constants.py       app-wide fixed values: ports, timeouts, limits, where the pages live
  config.py          DECK_* environment variables and .env (see .env.example)

  core/              the brains; no web or Windows code, so all of it is tested on Linux
    settings.py        the settings file: read, check every value, save
    actions.py         what a key, Panic and Undo do in OBS (and on the laptop)
    levels.py          volumes as the phone's sliders show them: OBS's own fader scale
    live.py            OBS's confirmed state, and Mic Guard watching the mic
    micguard.py        Mic Guard's arithmetic: when a level means "talking"
    deckgen.py         the first deck, built from OBS's scenes
    hub.py             ties phones, OBS and the laptop together
    sounds.py          the sound board: your own sounds, played into OBS
    chat.py            live chat from Twitch and YouTube, no account
    backups.py         automatic copies of the decks, and Restore
    updates.py         "a new version is out", only when turned on
    previews.py        scene pictures for scene keys, only while a phone asks
    buildinfo.py       which build this is (written by GitHub Actions)

  link/              phone security
    protocol.py        every phone message signed, numbered, checked
    pairing.py         paired phones and their secrets

  obs/               talking to OBS Studio
    client.py          our own small obs-websocket client
    find.py            reads OBS's own settings so nobody types a password
    fake.py            a stand-in OBS for tests and --fake-obs

  web/               the web server, one file per job
    server.py          the Server class: shared state, security checks, listening
    phone_link.py      the phone page and the live link; pairing by typed code
    app_window.py      the app window's page and its /api
    dock.py            the panel inside OBS
    setup_page.py      the plain Setup page (fallback)
    qr.py              QR codes

  system/            the laptop itself
    net.py             home-network addresses
    window.py          opens the app window (Edge app mode)
    icon.py            the app icon, drawn in code
    laptop.py          sounds, music keys, shortcuts, apps, websites (and their rules)
    win/               Windows only: the tray, Ctrl+Alt+P, sending keys and sounds

  utils/             small helpers with no app knowledge
    files.py           write a whole file safely

  ui/                the pages the app serves (plain HTML, CSS, JS; no build step)
    phone/             the phone page; sign.js signs every message, keys.js shows a tap's wait
    desktop/           the app window
```

### Rules of the road

- **Which way imports go:** `app.py` → `web/` → `core/`, `link/`, `obs/`, `system/` → `utils/`, `constants.py`. Nothing in `core/` imports `web/` or `system/win/`.
- **Constants:** a value used across the app goes in `constants.py`. A value that belongs to one protocol or module (OBS message codes, Windows message numbers, Mic Guard's maths) stays next to the code that uses it.
- **Settings from outside:** only through `config.py`, all named `DECK_…`. Command-line options win over them.
- **Windows-only code** lives in `system/win/` and is loaded only on Windows. Everything else has a fake or a stand-in, so tests run on Linux.
- **Names users see** come from `APP_NAME`. Never write the product name anywhere else (a test checks).
- **Comments** say why, not what: the reason a value is what it is, the rule a check enforces, the trap it avoids.
- **Every message, label and button** uses the words in the voice table of `docs/brand.md`.

## The phone page and the app window: `project_control/ui/`

Plain HTML, CSS and JavaScript, written for Chrome 95, no framework and no build step. Each page has one `index.html`, one CSS file and one JS file. Every page first loads `phone/design.css` (served at `/design.css`): the design system's tokens, themes and shared components ([design/system.md](design/system.md)). A page's own CSS holds only its layout and colours from tokens, never a raw colour for a theme. Labels and names are always set as text, never as HTML. The phone page signs every message with `sign.js`, and `keys.js` decides when a key says "Switching…" or "Didn't work" ([design/build-guide.md](design/build-guide.md), section 5).

## The Android app: `android/`

One Java file (`MainActivity.java`): a full-screen WebView of the phone page, with the screen kept on, and a tiny `AppBridge` for what a web page can't do (buzzing). Its name and version come from `project_control/__init__.py` at build time.

## The website: `website/`

`src/` holds the pages (`index.html`, `guide.html`), `site.css`, `site.js` and `img/`. `build.py` fills in the name, version, build number, downloads, What's new and the phone QR, and writes `public/` for Netlify. `screenshots.py` retakes the pictures from the real app.

## Builds: `.github/workflows/`

- `checks.yml`: tests and lint on every push.
- `builds.yml`: the Windows installer and zip, and the Android app, on every pull request and every change to `main`; on `main` it replaces the "Latest test build" release, which the website then serves.
