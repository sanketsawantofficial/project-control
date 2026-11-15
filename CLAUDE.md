# Project Control

A Windows app plus a phone page that turns a spare Android phone into a stream deck for OBS, with a co-pilot that catches mistakes (talking while muted, forgetting the replay buffer) before viewers do. "Project Control" is a working name; the product name isn't final.

## Where things stand

- Planning is done; no code yet. Next: stage 1, three test scripts in `spikes/` (OBS link, phone tap speed, Mic Guard). See `docs/roadmap.md`.
- Free first: build and test every feature free. No accounts, licences or payments until stage 6, after a free beta.
- The owner streams from a low-end Windows laptop with OBS and tests on an old Asus Android phone, about 2 hours a day. Keep explanations short and in plain English.

## Read before changing things

| Topic | File |
| --- | --- |
| What we're building and what ships first | `docs/product.md` |
| Parts, phone-laptop messages, settings file, security, speed targets | `docs/architecture.md` |
| Stages, days, release cycle, quality gates | `docs/roadmap.md` |
| Prices, fees, licences, running costs | `docs/business.md` |
| Colours, type, voice, UI rules | `docs/brand.md` |
| Legal must-dos | `docs/legal-checklist.md` |
| Current screens | `docs/design/*.png` |

The full living plan, the clickable design canvas and the deck are claude.ai artifacts linked in `docs/README.md`; cloud sessions can't open them, so the files here are the source of truth for code. When a decision changes, update the matching doc in the same pull request.

## Rules that don't bend

- **Name:** never hard-code the product name. Use one `APP_NAME` constant. Never use "Stream Deck" (Elgato's trademark) or "OBS" in our product name or icon; say "works with OBS Studio".
- **Privacy:** audio, video, chat, keystrokes and files never leave the user's laptop and phone. No telemetry by default; crash reports are opt-in.
- **Light on old hardware:** laptop app under 2% CPU and 100 MB RAM while streaming; tap to OBS action under 150 ms; Panic fully hidden under 300 ms; phone page under 300 KB and open in under 2 s.
- **Safety stays free forever:** Panic, Mic Guard and the pre-stream check are never paywalled.
- **Sounds:** users' own sound files stay on their PC. Never bundle meme or copyrighted sounds.
- **OBS plugin:** goes in its own public GPL repository later. Never copy OBS source code into this repo.

## Code conventions

- Laptop app: Python 3.11+, asyncio, aiohttp (HTTP + one WebSocket). OBS through obs-websocket v5 (`obsws-python`).
- Phone page: plain HTML, CSS and JavaScript. No framework and no build step; it must run on old Android Chrome.
- Put every Windows-only API (audio, media keys, tray, hotkeys) behind a small interface with a fake, so tests run on Linux. Windows-only packages carry `sys_platform == "win32"` markers in `requirements.txt`.
- UI: keys at least 96 px tall, tap targets at least 44 px, never colour alone, every tap answers within 300 ms. Words follow the voice table in `docs/brand.md`.
- Small pull requests from a branch; `main` stays working.

## Commands

```bash
python -m pytest          # tests
ruff check . && ruff format --check .   # lint and formatting
```

In cloud sessions, `scripts/cloud-setup.sh` (run by the SessionStart hook in `.claude/settings.json`) installs `requirements-dev.txt` into `.venv` and puts it first on PATH. If a package is missing, run `.venv/bin/python -m pip install -r requirements-dev.txt`.

## Testing on real hardware

Cloud sessions are Ubuntu with no OBS, microphone or phone. For anything that needs them, write short numbered steps for the owner to run on the Windows laptop, and record what they report (speed, CPU, phone model, Android and Chrome versions) in `spikes/RESULTS.md`.
