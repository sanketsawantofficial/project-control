# The rebuild: the new stack

The owner's decisions (27 November 2026):

- The product is rebuilt on the stack in the design canvas's main board, with the final designs and the new features.
- It is built from scratch, with a free hand on the architecture: the data, the messages and the parts are designed afresh, for the best app we can make. How they work is in [rebuild-architecture.md](rebuild-architecture.md).

| Part | Stack | Why (the canvas) | Folder |
| --- | --- | --- | --- |
| PC app | Rust with Slint | A real Windows app, no web page inside | `pc/` |
| Phone app | Kotlin with Compose Multiplatform | Android 6 and newer first, iPhone later | `phone/` |
| Website | TypeScript with Astro | Fast, plain pages; no server to break into | `site/` |

## How we get there without breaking the download page

- **Side by side (until 0.40.0).** The first Python app kept the download page until the rebuilt apps did everything it did:
  - `project_control/` (Python), `android/` (the WebView app) and `website/` (the Python-built site).
  - Then one pull request switches the downloads (step R6), and the old code leaves the repo. Git history keeps it.
- **A new, encrypted link.** The apps talk only to each other, never to the first Python app:
  - every message both ways is encrypted, and the phone trusts only its own PC;
  - pairing is by QR code, or by matching numbers on both screens.

  `tests/vectors/` holds worked examples that Node, Rust and Kotlin must all agree on (Python until 10 December 2026).
- **Decks carry over.** On first start, the new PC app offers to bring over the current app's decks and settings, without changing the old file. Phones pair again once.
- **The final designs go straight into the apps** ([design/build-guide.md](design/build-guide.md)).
  - Modules 42 to 82 move into steps R3 to R5.
  - Modules 38 to 41 were built in the current app. Their rules carry over: the Midnight colours, the key timers (`keys.js`), the OBS requests and the Deck as built.
- **Nothing pretends.** A screen shows only what the app really does.

## Steps

One module each, one pull request at a time, each merged to `main` when its checks pass. R1 and R2, and every risky part (Panic, Mic Guard, pairing and signing, Windows-only parts), are Max; screens built from shared parts are Normal.

| Step | What | Done when |
| --- | --- | --- |
| R1 Foundations | This plan and the architecture; the three folders; checks for all three in GitHub Actions; the sign-in signature in Rust and Kotlin, agreeing with Python; a first Slint window with the About Slint notice; a first Android app; an Astro site that builds | All three build on GitHub; the signing examples pass in Python, Rust and Kotlin |
| R2 PC core (Rust) | The settings and the deck; bringing the current app's decks over; our own small OBS client and a stand-in OBS; live state; Mic Guard's rules; actions with Undo; Panic; the encrypted link (pairing by QR and by matching numbers, sign-in, the messages) | Rust tests drive the core against the stand-in OBS and a stand-in phone, on Linux |
| R2a to R2f | R2 in six modules: **R2a** the OBS client and stand-in OBS (built); **R2b** the settings, the deck and bringing decks over (built); **R2c** live state and Mic Guard (built); **R2d** actions with Panic and Undo (built); **R2e** the encrypted link (built); **R2f** the hub: what phones and the PC say to each other (built) | Each with its Rust tests |
| R3 PC app (Slint) | The Midnight look; Home, the Deck editor, Phones (QR code), Settings, Mic Guard, first run; the tray, Ctrl+Alt+P and Ctrl+Alt+U, sounds and Mic everywhere behind interfaces with fakes; the installer; the panel inside OBS | Installs, starts and uninstalls on Windows in GitHub Actions; the owner measures CPU and memory on the laptop |
| R3a to R3i | R3 in nine modules: **R3a** the engine, everything the app does without its window (built); **R3b** the Midnight look, Home and About (built); **R3c** Phones: the QR code, matching numbers, finding the PC on the network (built); **R3d** the Deck and the key editor (built); **R3e** Settings with Mic Guard (built); **R3f** the Windows parts (started: Ctrl+Alt+P and every laptop key); **R3g** the installer (written, checked in Actions); **R3h** the panel inside OBS (started: the server, the page and its checks); **R3i** first run (first part built) | Each with its tests |
| R4 Phone app (Kotlin) | Pairing (camera and matching numbers); the Deck; key states; Mic Guard; Panic with Undo; Look; Hindi; Sounds; Chat; Preview; tally; the rest of the phone modules | Every phone module of the final designs; runs on Android 6 and newer; tried on the owner's Asus |
| R5 Website (Astro) | Home, Download, Docs, Privacy, Terms, Licences, the owner's Studio | Netlify builds it; every page and link of today's site is there |
| R6 Switch | The downloads become the rebuilt apps; the phone app takes the first Android app's id, so it installs over it; the Python app, the WebView app and the Python site leave | The owner has streamed with the new apps. Done in 0.40.0: downloads switched, old code removed |

## What changes for people

- **The phone:** the Android app does everything; the deck no longer opens in a phone's browser. iPhone gets its own build later, from the same Kotlin code.
- **Privacy on the Wi-Fi:** nobody else on the network can read the chat or the scene names, or fake what the PC shows.
- **The panel inside OBS** stays a small web page that the PC app serves, because OBS docks are web pages.
- **The PC app** is a single program that starts fast; no Python inside.
- **Since the switch** (0.40.0) the phone app installs over the first Android app, with the same id.

## Rules for the new code

Everything under "Rules that don't bend" in CLAUDE.md still holds. On top:

- **Slint's free licence** (Royalty-free 2.0) needs a notice that the app uses Slint: either Slint's `AboutSlint` widget in the app's About screen, or Slint's official badge on the public page the app is downloaded from. We use the badge (owner, 5 December 2026: on the website, not in the app): small in the download page's footer, and on the licences page. `tests/test_site_slint.py` fails if it leaves the download page. Without it, we would need Slint's paid licence.
- **The product name** comes from `APP_NAME` in `project_control/__init__.py` until R6, read by each build. It moves to one shared file at the switch.
- **The version** comes from `__version__` in `project_control/__init__.py` for every app, read the same way. Every pull request to `main` raises it, as today.
- **Every new package gets a row** in [legal-checklist.md](legal-checklist.md) before it is added, after a look at what it brings with it. No GPL or LGPL in anything we ship.
- **Pinned tools:** Rust in `pc/rust-toolchain.toml`, Gradle in `apps.yml`, every phone library in `phone/gradle/libs.versions.toml`, the website's packages in `site/package-lock.json`. A new version is taken only when it is at least two weeks old.

## Checks

| Part | Here (cloud session) | GitHub Actions (`apps.yml`) |
| --- | --- | --- |
| PC app | `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` in `pc/` | The same on Linux; the app built and started on Windows |
| Phone app | `gradle -p phone :shared:jvmTest :androidApp:assembleRelease` (Gradle 9.9.1, `ANDROID_HOME` set) | The same |
| Website | `npm ci`, `npm run check`, `npm run build` in `site/` | The same |
| The repo's own checks | `npm test` at the top (Node; Python until 10 December 2026) | The same |
