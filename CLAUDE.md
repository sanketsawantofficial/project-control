# KreZ Control

A Windows app, a phone page and an Android app that turn a spare Android phone into a control deck for streaming and work (OBS Studio, meetings, everyday shortcuts), with a safety net that catches mistakes (talking while muted, forgetting the replay buffer) before viewers do. The product is called "KreZ Control" (said "Crazy Control"), the owner's choice on 20 November 2026 (it replaced "KreZ Pad" and "EZ Dock"). The repository (`project-control`) and the code folder (`project_control`) keep the old working name; users never see it.

**New here? Read `docs/HANDOFF.md` first:** what the owner asked for, what was done, and what comes next.

## Where things stand

- **The rebuild (owner, 27 November 2026):** the product is rebuilt from scratch on a new stack, with a free hand on the architecture. The PC app is Rust with Slint (`pc/`), the phone app Kotlin with Compose Multiplatform (`phone/`), the website TypeScript with Astro (`site/`). The steps (R1 to R6) are in `docs/rebuild.md`, how the new apps work in `docs/rebuild-architecture.md`. New screens and features go into the new apps. The current Python app, the WebView Android app and the Python website stay on the download page until the switch (R6). R1, the foundations, is done; R2, the PC core in Rust, is under way (R2a the OBS client and stand-in OBS, R2b the deck file, R2c live state with Mic Guard and R2d actions with Panic and Undo, R2e the encrypted link and R2f the hub are done: R2 is complete). R3, the PC app in Slint, is under way, in nine modules (R3a to R3i): R3a, the engine, R3b, the Midnight look with Home, R3c, Phones, R3d, the Deck with its editor, R3e, Settings with Mic Guard, R3f, the Windows parts (`pc/system`), R3g, the installer, and R3h, the panel inside OBS, are built; R3i, first run, has its first part; Mic Guard hearing the mic through Windows waits on a decision (`docs/rebuild-architecture.md`). R4, the phone app, has pairing, the deck, Mic Guard, the check, Levels, Look, Sounds, the tally light and Twitch chat; left: YouTube and Kick chat, Hindi. R5, the website in Astro, is built, with the Studio. R6, the switch, has started (0.40.0): Netlify builds `site/`, and the downloads are the new apps; next, the old code leaves the repo.
- Building has started. Stage 1 is written: three test scripts in `spikes/` (OBS link, phone tap speed, Mic Guard) on top of the first real parts in `project_control/`. Next: the owner runs them on the laptop (`spikes/README.md`) and the numbers go in `spikes/RESULTS.md`. Stage 2's first usable deck is written too (`python -m project_control`; owner's steps in `docs/try-the-app.md`), tested against the stand-in OBS and a real Chromium. The Windows-only parts (`project_control/system/win/`) are untested until the owner runs them. See `docs/roadmap.md`.
- The final designs (27 November 2026) are in the design canvas and copied into `docs/design/build-guide.md`, which wins if the two disagree. `docs/modules.md` has one module per screen (38 to 82); 38 to 41 are the base the rest copy.
- The plan was reviewed on 15 November 2026. `docs/decisions.md` lists what changed, why, and what the owner still has to decide. Read it before proposing a change of direction, and add a line to it when a decision changes. The licence and pricing decisions are on hold until there is a working product; don't raise them again unless a task needs one. The name is a working name: none of the checks in `docs/brand.md` has been run on it, and they must pass before money is spent on it.
- Free first: build and test every feature free. No accounts, licences or payments until stage 6, after a free beta.
- Code first (owner, 20 November 2026): work on the project code only. Pricing, Pro features, accounts, backend, store accounts and name searches wait until the owner has used and tested the free app. Don't raise them.
- The owner streams from a low-end Windows laptop with OBS and tests on an old Asus Android phone, about 2 hours a day. Keep explanations short and in plain English.

## How we work

The owner tests from the download website, so work goes to `main` in batches of a few modules (owner, 28 November 2026; before, after every change): pull request from `develop`, wait for checks, merge. GitHub then rebuilds the release, and Netlify's build waits for that release before publishing, so the website always serves the newest build. Retake the website's pictures (`python website/screenshots.py`) whenever a screen changes. Every pull request to `main` raises `__version__` in `project_control/__init__.py` (owner, 21 November 2026): the last number for fixes, the middle one for new features; the Version check fails otherwise. Keep `docs/status.md` ("Where we are", the first page of the owner's private Studio) up to date in the same pull request: progress and what's left, in plain words.

End every reply with one last line: **Next: Max** or **Next: Normal**, for the next step, and what to send (owner, 27 November 2026). Max for the base and for risky parts (Panic, Mic Guard, pairing and signing, Windows-only parts, message changes); Normal for screens built from the shared parts, words, docs and the website.

One module or screen at a time, four steps each: basics, design, doc, code (owner, 20 November 2026). The list of modules and where each stands is `docs/modules.md`; update it in the same pull request as the work. Branches: `main` is what the owner downloads; `develop` is the working branch; each module gets a short branch off `develop` named `module/<name>`, merged by pull request, then deleted. Never leave old branches behind.

## Read before changing things

| Topic | File |
| --- | --- |
| What we're building, our promises, what ships first | `docs/product.md` |
| Parts, phone-laptop messages, Mic Guard, settings file, security, speed targets | `docs/architecture.md` |
| Stages, days, waits to start early, what each stage must prove | `docs/roadmap.md` |
| Prices, fees, licences, running costs | `docs/business.md` |
| The name, words we use, colours, type, voice, UI rules | `docs/brand.md` |
| Legal must-dos; the licence of every package | `docs/legal-checklist.md` |
| What we decided and why; open decisions | `docs/decisions.md` |
| Every module, its four steps and where it stands | `docs/modules.md` |
| Everything the app will do (streaming and work), and its status | `docs/feature-map.md` |
| The final designs for code: colours, shared parts, key states, sizes, words, tests, flows | `docs/design/build-guide.md` |
| Wireframes for the planned screens | `docs/design/wireframes.md` |
| The download website on Netlify, and the owner's private Studio | `docs/website.md` |
| Where every piece of code lives, and the rules for adding more | `docs/code-structure.md` |
| Current screens, and where they are behind the plan | `docs/design/` |
| How the owner runs the stage 1 tests; what they measured | `spikes/README.md`, `spikes/RESULTS.md` |
| The rebuild: the new stack, steps R1 to R6, rules for the new code, their checks | `docs/rebuild.md` |
| How the new apps work: parts, the encrypted link, pairing, data, tests | `docs/rebuild-architecture.md` |

The blueprint, the clickable design canvas and the deck are claude.ai artifacts linked in `docs/README.md`. A cloud session may not be able to open them, and they lag behind the last review, so the files here are the source of truth for code. When a decision changes, update the matching doc in the same pull request.

## Rules that don't bend

- **Name:** never hard-code the product name. Use one `APP_NAME` constant. Never use "OBS" or Elgato's "Stream Deck" trademark in our product name or icon; say "works with OBS Studio". In anything users read, call our product a "control deck" (or a "stream controller" where the page is about streaming) and its grid of keys a "deck". Don't call it a "co-pilot": that word belongs to Microsoft's AI.
- **Privacy:** audio, video, chat, keystrokes and files never leave the user's laptop and phone. No telemetry by default; crash reports are opt-in. Mic Guard reads a sound level only; nothing is recorded. The app never watches the keyboard.
- **Never in the stream's path:** we only send commands to OBS. If our app stops, the stream carries on.
- **Never guess:** the phone shows a state only after OBS has confirmed it.
- **Light on old hardware:** laptop app under 2% CPU and 100 MB RAM while streaming; tap to OBS action under 150 ms for half of taps and under 300 ms for 95 of 100; Panic fully hidden under 300 ms; phone page under 300 KB and open in under 2 s.
- **Safety stays free forever:** Panic, Mic Guard (talking while muted and a silent mic) and the pre-stream check are never paywalled.
- **Say only what we measured:** no number goes on a screen, a store page or the website without a measurement in `spikes/RESULTS.md` or a later test report.
- **Sounds:** users' own sound files stay on their PC. Never bundle meme or copyrighted sounds.
- **Licences:** no GPL or LGPL package in the laptop app, the phone page, the Android app or the new apps until the open-source decision is made. Check a package's licence, and what it brings with it, before adding it, and add its row to `docs/legal-checklist.md`. Slint is used under its Royalty-free licence, which needs its About notice in the PC app and its badge on the download page.
- **OBS plugin:** not planned for the first release. If we build one, it goes in its own public GPL repository. Never copy OBS source code into this repo.

## Where the code lives

| Folder | What's in it |
| --- | --- |
| `project_control/` | The laptop app (PC app), laid out in [`docs/code-structure.md`](docs/code-structure.md): `core/` the brains (settings, actions, live OBS state, Mic Guard, hub), `link/` phone security, `obs/` the OBS client and stand-in, `web/` the server split by job, `system/` the laptop itself (`win/` is Windows-only), `utils/` helpers, `ui/` the phone page and the app window. App-wide values in `constants.py`; `DECK_*` settings from the environment in `config.py` (`.env.example`). `APP_NAME` lives in `__init__.py` |
| `android/` | The Android app: a Java WebView around the phone page, built by Gradle in GitHub Actions |
| `scripts/` | `build_windows.py` makes the Windows zip; `cloud-setup.sh` prepares cloud sessions; `export_current_app.py` writes what the new PC app takes from the current one (the action list, a sample deck file) |
| `installer/` | `setup.iss`, the Inno Setup script for the Windows Setup.exe |
| `website/` | The download website: `src/` is the pages, `build.py` fills in the name, version and downloads; `vault.py` and `owner/` build the owner's encrypted Studio (plans, wireframes, screens, branding); `netlify.toml` at the top tells Netlify how to build it |
| `.github/workflows/` | `checks.yml` runs tests and lint; `builds.yml` builds the downloads and publishes the "Latest test build" release from `main` |
| `spikes/` | Stage 1 test scripts, run as `python -m spikes.obs_link`, `spikes.tap_speed`, `spikes.mic_guard`; the test phone page is in `spikes/phone/` |
| `tests/` | Everything runs on Linux against the stand-in OBS. `--fake-obs` on any spike does the same by hand. `tests/vectors/` holds worked examples that Python, Rust and Kotlin all check |
| `pc/` | The new PC app, a Rust workspace: `core/` the brains (no Windows code, no window), `obs/` the OBS client and the stand-in OBS, `link/` the encrypted phone link, `system/` the Windows parts (the only `unsafe`), `app/` the engine that starts everything (tested without a window) and the Slint window. Rust's version is pinned in `rust-toolchain.toml` |
| `phone/` | The new phone app, Kotlin with Gradle: `shared/` the link and the screens (Android now, iPhone later), `androidApp/` the Android app. Every version in `gradle/libs.versions.toml` |
| `site/` | The new website, Astro and TypeScript: `src/pages/`, `src/styles/`, and `src/lib/product.ts` for the name and version |

## Code conventions

- Laptop app: Python 3.11+, asyncio, aiohttp (HTTP + one WebSocket). OBS through obs-websocket v5 with our own small client on aiohttp's WebSocket; no OBS library.
- Phone page: plain HTML, CSS and JavaScript. No framework and no build step. Write for Chrome 95 until the owner's phone is recorded in `spikes/RESULTS.md`; anything newer needs a fallback.
- Android app (stage 3): a thin shell around the same page. Anything only the app can do goes through one small `bridge` object in the page, with a plain-browser fallback.
- Test OBS code against the stand-in in `project_control/obs/fake.py`; when the app needs a new OBS request, teach the stand-in the same request first.
- Put every Windows-only API (audio, media keys, tray, hotkeys) behind a small interface with a fake, so tests run on Linux. Windows-only packages carry `sys_platform == "win32"` markers in `requirements.txt`.
- Security: sign and number every message from a phone; show labels, scene names and chat as plain text, never as HTML; the phone can never create a key that runs a program, shortcut or website.
- UI: keys at least 96 px tall at the Large and Medium sizes (Small and List are the owner's choice for more keys: at least 56 px), tap targets at least 44 px, never colour alone, every tap answers within 300 ms. Words follow the voice table in `docs/brand.md`.
- Small pull requests from a branch; `main` stays working.
- The new apps ([rebuild.md](docs/rebuild.md)):
  - **PC app:** Rust, `cargo fmt` and `cargo clippy -D warnings` clean; Slint with the software renderer; no `unsafe` outside the Windows parts, which sit behind interfaces with fakes as above.
  - **Phone app:** Kotlin; shared code in `phone/shared` (commonMain), Android-only code in `androidMain` or `androidApp`; Android 6 (API 23) and newer; crypto from the system's own libraries, never our own.
  - **Website:** Astro, TypeScript strict, pages built ahead of time, no script on a page unless it needs one.
  - The name and version are read from `project_control/__init__.py` by every build until the switch; never typed into the new code.

## Commands

```bash
python -m pytest          # tests
ruff check . && ruff format --check .   # lint and formatting
```

The new apps (Gradle 9.9.1 and the Android SDK, with `ANDROID_HOME` set, for the phone app):

```bash
cd pc && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
gradle -p phone :shared:jvmTest :androidApp:assembleRelease
cd site && npm ci && npm run check && npm run build
```

The tests run with the internet blocked (`--allow-hosts` in `pyproject.toml`): a test may talk to this computer only. GitHub Actions runs the same checks only on pull requests into `main` (owner, 28 November 2026), to save the free build minutes of a private repository: run every check above yourself before pushing to `develop`, and send work to `main` in batches rather than after each module.

In cloud sessions, `scripts/cloud-setup.sh` (run by the SessionStart hook in `.claude/settings.json`) installs `requirements-dev.txt` into `.venv` and puts it first on PATH. If a package is missing, run `.venv/bin/python -m pip install -r requirements-dev.txt`.

## Testing on real hardware

Cloud sessions are Ubuntu with no OBS, microphone or phone. For anything that needs them, write short numbered steps for the owner to run on the Windows laptop, and record what they report (speed, CPU, phone model, Android and Chrome versions) in `spikes/RESULTS.md`.
