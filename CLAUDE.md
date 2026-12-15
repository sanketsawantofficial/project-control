# KreZ Control

A Windows app and an Android app that turn a spare Android phone into a control deck for everything on the laptop: work, editing, streaming, gaming and everyday shortcuts. OBS Studio is one app it works with, not the centre (owner, 10 December 2026, plan 9.2). A safety net catches mistakes (talking while muted, forgetting the replay buffer) before anyone sees them. The product is called "KreZ Control" (said "Crazy Control"), the owner's choice on 20 November 2026 (it replaced "KreZ Pad" and "EZ Dock"). The repository (`project-control`) keeps the old working name; users never see it. The name and version live in `product.toml`.

**Start here:** `docs/plan.md` › Now, Next, Later is the one list of what's being worked on. Take the top item of Now; one item at a time. `docs/status.md` says where things stand in plain words; `docs/HANDOFF.md` is the history.

## Where things stand

- The apps: PC in Rust with Slint (`pc/`), phone in Kotlin with Compose Multiplatform (`phone/`), website in Astro (`site/`). They are the only apps; never call them "new". The old Python apps left on 3 December 2026 (Git history keeps them).
- The goal is a production app on the level of Elgato's Stream Deck app and Touch Portal (owner, 14 December 2026): test as a person would, on a clean PC first, and fix before adding.
- Free first: no accounts, licences, payments, pricing or store accounts until the owner has used and tested the free app. Don't raise them. Open decisions are at the top of `docs/decisions.md`; add a line there when a decision changes.
- The owner streams from a low-end Windows laptop with OBS and tests on an old Asus Android phone, about 2 hours a day. Keep explanations short and in plain English.

## How we work

- **The plan:** `docs/plan.md` numbers everything ("do 4.2" means row 4.2), and its Now, Next, Later list orders it (owner, 14 December 2026). A request that arrives during work gets one Inbox row and goes to Later until the owner moves it; say so in one line and finish the item in hand first (owner, 10 December 2026).
- **Each item:** research how well-made tools do it, build every state (empty, error, offline, every size), walk the real flow with pictures, run `npm run check:changed`, then mark it Done in the plan.
- **Normal mode changes nothing** (owner, 14 December 2026): outside Edit deck (PC) and an edit mode turned on on purpose (phone), a press only runs the key. No drag, right-click, double-click or slider saves anything there.
- **Branches** (owner, 5 December 2026): `feature/<name>`, `module/<name>` or `theme/<name>` from `develop`, merged back into `develop` by pull request, then deleted. A cloud session's `claude/...` branch is renamed first.
- **Each pull request into develop** holds, with the change: a point under Unreleased in `docs/changelog.md` for anything a person would notice (New, Improved or Fixed; plain words, no code or plan numbers, for someone who never saw the code); the plan row and `docs/status.md` updated; new pictures if a screen changed (`npm run pc-shots`, `npm run phone-shots`). The body is Before, After, How.
- **Releases** (`docs/versions.md`, `docs/release-checklist.md`): `develop` goes into `main` only for a large batch or when the owner asks (GitHub's build minutes are limited). That pull request raises `VERSION` in `product.toml` by Semantic Versioning (1.0.0-beta.N while testing, then 1.0.0) and renames Unreleased in the changelog to that version and date. A number is never used twice. GitHub then builds the downloads, the tag and the named release; the website's What's new is made from the changelog.
- **Bugs and ideas** go in GitHub Issues (the two forms; labels bug, enhancement, polish, known issue), not in chat. A confirmed bug that won't be fixed in the next version goes in docs/known-issues.md, and comes out in the PR that fixes it.
- **The website** has no hidden pages, passwords or owner-only areas: the owner's docs live in this repository.
- **Credits are expensive:** read only the docs a task needs, keep docs short, one plan item per batch.

Replies are plain: no fixed last line.

## Read before changing things

| Topic | File |
| --- | --- |
| What we're building, our promises, what ships first | `docs/product.md` |
| Parts, phone-laptop messages, Mic Guard, settings file, security, speed targets | `docs/architecture.md` |
| Stages, days, waits to start early, what each stage must prove | `docs/roadmap.md` |
| Prices, fees, licences, running costs | `docs/business.md` |
| Design rules, start here: style guide, sizes, words, voice | `docs/design/README.md` (then `system.md`, `docs/brand.md`) |
| Legal must-dos; the licence of every package | `docs/legal-checklist.md` |
| What we decided and why; open decisions (older ones in `docs/decisions-archive.md`) | `docs/decisions.md` |
| What's being worked on: Now, Next, Later, every numbered item | `docs/plan.md` |
| Version numbers, releases and the release checklist | `docs/versions.md`, `docs/release-checklist.md` |
| Every module, its four steps and where it stands | `docs/modules.md` |
| Everything the app will do (streaming and work), and its status | `docs/feature-map.md` |
| The final designs for code: colours, shared parts, key states, sizes, words, tests, flows | `docs/design/build-guide.md` |
| The download website on Netlify | `docs/website.md` |
| Where every piece of code lives, and the rules for adding more | `docs/code-structure.md` |
| Current screens, and where they are behind the plan | `docs/design/` |
| What was measured on the owner's laptop and phone | `spikes/RESULTS.md` |
| The rebuild: the new stack, steps R1 to R6, rules for the new code, their checks | `docs/rebuild.md` |
| How the apps work: parts, the encrypted link, pairing, data, tests | `docs/rebuild-architecture.md` |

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
- **Licences:** no GPL or LGPL package in the apps until the open-source decision is made. Check a package's licence, and what it brings with it, before adding it, and add its row to `docs/legal-checklist.md`. Slint is used under its Royalty-free licence, met by its official badge on the download page (small, in the footer) and on the website's licences page (section 2(b) of the licence); the app shows no Slint notice, so the badge must never leave the download page.
- **OBS plugin:** not planned for the first release. If we build one, it goes in its own public GPL repository. Never copy OBS source code into this repo.

## Where the code lives

| Folder | What's in it |
| --- | --- |
| `scripts/` | Node scripts, no packages: `product.mjs` gives the builds the name, version and file-name slug; `semver.mjs`, `version-check.mjs` and `changelog.mjs` (version numbers and release notes); `pc-shots.mjs` and `phone-shots.mjs` take the apps' pictures; `link-vectors.mjs` writes the link's worked examples; `cloud-setup.sh` prepares cloud sessions |
| `installer/` | `pc-setup.iss`, the Inno Setup script for the PC app's Setup.exe |
| `.github/workflows/` | `checks.yml` the repo's checks (`npm test`); `apps.yml` builds and tests the three apps; `builds.yml` builds the downloads from `main`: "Latest test build" and the version's own release; `version.yml` checks the version and its changelog entry; `walk.yml` a clean PC and phone used as a person would |
| `spikes/` | `RESULTS.md`: what was measured on the owner's laptop and phone |
| `tests/` | The repo's checks (`*.test.mjs`, Node's built-in runner): the docs and what the apps share. `tests/vectors/` holds worked examples that Node, Rust and Kotlin all check |
| `pc/` | The PC app, a Rust workspace: `core/` the brains (no Windows code, no window), `obs/` the OBS client and the stand-in OBS, `apps/` other apps through their local APIs (vMix, Streamlabs Desktop) with stand-ins, `link/` the encrypted phone link, `system/` the Windows parts (the only `unsafe`), `app/` the engine that starts everything (tested without a window) and the Slint window. Rust's version is pinned in `rust-toolchain.toml` |
| `phone/` | The phone app, Kotlin with Gradle: `shared/` the link and the screens (Android now, iPhone later), `androidApp/` the Android app. Every version in `gradle/libs.versions.toml` |
| `site/` | The website, Astro and TypeScript: `src/pages/`, `src/styles/`, `scripts/prepare.mjs` (downloads, What's new from `docs/changelog.md` and `docs/known-issues.md`); `netlify.toml` at the top tells Netlify how to build it |

## Code conventions

- OBS through obs-websocket v5 with our own small client (`pc/obs`); no OBS library. Test OBS code against the stand-in OBS in `pc/obs` (FakeObs); when the app needs a new OBS request, teach the stand-in the same request first.
- Put every Windows-only API (audio, media keys, tray, hotkeys) behind a small interface with a fake, so tests run on Linux (`pc/system`).
- Security: sign and number every message from a phone; show labels, scene names and chat as plain text, never as HTML; the phone can never create a key that runs a program, shortcut or website.
- UI: square keys; on a phone three across upright and three rows on its side (owner, 10 December 2026); keys at least 96 px tall at the Large and Medium sizes upright (on a phone on its side, and at Small and List, at least 56 px), tap targets at least 44 px, never colour alone, every tap answers within 300 ms. Words follow the voice table in `docs/brand.md`.
- Small pull requests from a branch; `main` stays working.
- The apps ([rebuild.md](docs/rebuild.md)):
  - **PC app:** Rust, `cargo fmt` and `cargo clippy -D warnings` clean; Slint with the software renderer; no `unsafe` outside the Windows parts, which sit behind interfaces with fakes as above.
  - **Phone app:** Kotlin; shared code in `phone/shared` (commonMain), Android-only code in `androidMain` or `androidApp`; Android 6 (API 23) and newer; crypto from the system's own libraries, never our own.
  - **Website:** Astro, TypeScript strict, pages built ahead of time, no script on a page unless it needs one.
  - The name and version are read from `product.toml` by every build; never typed into the code.

## Commands

```bash
npm test                  # the docs and what the apps share (Node 22, no packages)
npm run check             # every check below, one line each; npm run check:changed for only what changed
npm run ship -- feature/x "Title" "What changed"   # checks, commits, pull request into develop, merge, clean up
```

The apps (Gradle 9.9.1 and the Android SDK, with `ANDROID_HOME` set, for the phone app):

```bash
cd pc && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
cd pc && cargo deny check licenses bans sources   # cargo install --locked cargo-deny; pc/deny.toml
gradle -p phone :shared:jvmTest :androidApp:assembleRelease
cd site && npm ci && npm run check && npm run build
```

The checks run with the internet blocked (`tests/no-internet.mjs`): a check may talk to this computer only. GitHub Actions runs the same checks only on pull requests into `main` (owner, 28 November 2026), to keep build runs few (the repository is public since 11 December 2026, so its minutes are free): run every check above yourself before pushing to `develop`, and send work to `main` in batches rather than after each module.

In cloud sessions, `scripts/cloud-setup.sh` (run by the SessionStart hook in `.claude/settings.json`) puts Gradle 9.9.1 (`/opt/gradle-9.9.1/bin`) ahead of the image's older Gradle, which the Android plugin refuses. The repo has no Python (owner, 10 December 2026): its checks and scripts are Node.

## Testing on real hardware

Cloud sessions are Ubuntu with no OBS, microphone or phone. For anything that needs them, write short numbered steps for the owner to run on the Windows laptop, and record what they report (speed, CPU, phone model, Android and Chrome versions) in `spikes/RESULTS.md`.
