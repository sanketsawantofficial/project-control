# KreZ Control

A Windows app and an Android app that turn a spare Android phone into a control deck for everything on the laptop: work, editing, streaming, gaming and everyday shortcuts. OBS Studio is one app it works with, not the centre (owner, 10 December 2026, plan 9.2). A safety net catches mistakes (talking while muted, forgetting the replay buffer) before anyone sees them. The product is called "KreZ Control" (said "Crazy Control"), the owner's choice on 20 November 2026 (it replaced "KreZ Pad" and "EZ Dock"). The repository (`project-control`) keeps the old working name; users never see it. The name and version live in `product.toml`.

**New here? Read `docs/HANDOFF.md` first:** what the owner asked for, what was done, and what comes next.

## Where things stand

- **The rebuild (owner, 27 November 2026) is done:** the product was rebuilt from scratch, and the rebuilt apps are the only apps (owner, 3 December 2026: "this is our main app"; never call them "new"). The PC app is Rust with Slint (`pc/`), the phone app Kotlin with Compose Multiplatform (`phone/`), the website TypeScript with Astro (`site/`). The steps (R1 to R6) are in `docs/rebuild.md`, how the apps work in `docs/rebuild-architecture.md`. All six steps are done (0.41.0): the PC app with its Windows parts, installer and the panel inside OBS; Mic Guard through OBS, and through Windows while OBS is closed; the phone app with pairing, the deck, Mic Guard, the check, Levels, Look, Sounds, the tally light, Twitch, YouTube and Kick chat, and Hindi; the Astro website. Next: the owner tries it all on the laptop and phone (`docs/try-the-app.md`), then the final designs' remaining screens (`docs/modules.md`).
- The old Python app, the WebView Android app, the Python website and the stage 1 test scripts left the repo on 3 December 2026 (Git history keeps them). Measurements still go in `spikes/RESULTS.md`.
- The final designs (27 November 2026) are in the design canvas and copied into `docs/design/build-guide.md`, which wins if the two disagree. `docs/modules.md` has one module per screen (38 to 82); 38 to 41 are the base the rest copy.
- The plan was reviewed on 15 November 2026. `docs/decisions.md` lists what changed, why, and what the owner still has to decide. Read it before proposing a change of direction, and add a line to it when a decision changes. The licence and pricing decisions are on hold until there is a working product; don't raise them again unless a task needs one. The name is a working name: none of the checks in `docs/brand.md` has been run on it, and they must pass before money is spent on it.
- Free first: build and test every feature free. No accounts, licences or payments until stage 6, after a free beta.
- Code first (owner, 20 November 2026): work on the project code only. Pricing, Pro features, accounts, backend, store accounts and name searches wait until the owner has used and tested the free app. Don't raise them.
- The owner streams from a low-end Windows laptop with OBS and tests on an old Asus Android phone, about 2 hours a day. Keep explanations short and in plain English.

## How we work

The owner tests from the download website, so work goes to `main` in batches of a few modules (owner, 28 November 2026; before, after every change): pull request from `develop`, wait for checks, merge. GitHub then rebuilds the release, and Netlify's build waits for that release before publishing, so the website always serves the newest build. Retake the PC app's pictures (`npm run pc-shots`) whenever a screen changes, and the phone's (`npm run phone-shots`) when a phone screen does. Every pull request to `main` raises `VERSION` in `product.toml` (owner, 21 November 2026) by Semantic Versioning, as `docs/versions.md` says (owner, 14 December 2026: 1.0.0-beta.N while testing, then 1.0.0), and renames Unreleased in `docs/changelog.md` to that version and date; the Version check fails otherwise. Every change a person would notice gets a point under Unreleased in `docs/changelog.md` in its own pull request, written for someone who never saw the code. Keep `docs/status.md` ("Where we are") up to date in the same pull request: progress and what's left, in plain words.

One module or screen at a time, four steps each: basics, design, doc, code (owner, 20 November 2026). The list of modules and where each stands is `docs/modules.md`; update it in the same pull request as the work. Branches (owner, 5 December 2026):

- `main` is what the owner downloads. Only `develop` merges into it, by pull request, with `VERSION` raised, and only for a large batch or when the owner asks (owner, 10 December 2026): GitHub's build minutes are limited.
- `develop` is the working branch. Every feature, module or theme branch starts from `develop` and merges back into `develop` by pull request, never straight into `main`.
- Name a branch for what it holds: `module/<name>`, `feature/<name>` or `theme/<name>`. A cloud session's own `claude/...` branch is renamed to one of these before it is merged.
- After a merge, delete the branch. Never leave old branches behind.

How each piece of work is done (owner, 10 December 2026), in full in `docs/plan.md`, the one numbered list of everything to build ("do 4.2" means its item 4.2; its first lines say what's Now and Next):

- Research first: how well-made tools handle it, and the standard (WCAG 2.2 AA, Nielsen's heuristics, Material 3, Fluent 2). Then build it whole, walk the real flow with screenshots, and run `npm run check:changed` before calling it done.
- A new request that arrives during work (owner, 10 December 2026, said twice): write one Inbox row in `docs/plan.md` with the plan item it belongs to, say so in one line, and go straight back to the step in hand. Never start on it, research it or change code for it until the plan reaches its item; finish and ship the step in hand first.
- Credits are expensive: read only the docs a task needs, use `npm run check:changed` (one line per step, a log only on failure), and do one plan step per batch.

Replies are plain: no fixed last line (the owner dropped "Next: Max / Next: Normal" on 5 December 2026).

## Read before changing things

| Topic | File |
| --- | --- |
| What we're building, our promises, what ships first | `docs/product.md` |
| Parts, phone-laptop messages, Mic Guard, settings file, security, speed targets | `docs/architecture.md` |
| Stages, days, waits to start early, what each stage must prove | `docs/roadmap.md` |
| Prices, fees, licences, running costs | `docs/business.md` |
| The name, words we use, colours, type, voice, UI rules | `docs/brand.md` |
| Legal must-dos; the licence of every package | `docs/legal-checklist.md` |
| What we decided and why; open decisions (older ones in `docs/decisions-archive.md`) | `docs/decisions.md` |
| Every module, its four steps and where it stands | `docs/modules.md` |
| Everything the app will do (streaming and work), and its status | `docs/feature-map.md` |
| The final designs for code: colours, shared parts, key states, sizes, words, tests, flows | `docs/design/build-guide.md` |
| Wireframes for the planned screens | `docs/design/wireframes.md` |
| The download website on Netlify | `docs/website.md` |
| Where every piece of code lives, and the rules for adding more | `docs/code-structure.md` |
| Current screens, and where they are behind the plan | `docs/design/` |
| How the owner runs the stage 1 tests; what they measured | `spikes/README.md`, `spikes/RESULTS.md` |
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
| `scripts/` | Node scripts, no packages: `product.mjs` gives the builds the name, version and file-name slug; `version-check.mjs`; `pc-shots.mjs` and `phone-shots.mjs` take the apps' pictures; `link-vectors.mjs` writes the link's worked examples; `cloud-setup.sh` prepares cloud sessions |
| `installer/` | `pc-setup.iss`, the Inno Setup script for the PC app's Setup.exe |
| `.github/workflows/` | `checks.yml` the repo's checks (`npm test`); `apps.yml` builds and tests the three apps; `builds.yml` builds the downloads and publishes "Latest test build" from `main`; `version.yml` |
| `spikes/` | `RESULTS.md`: what was measured on the owner's laptop and phone |
| `tests/` | The repo's checks (`*.test.mjs`, Node's built-in runner): the docs and what the apps share. `tests/vectors/` holds worked examples that Node, Rust and Kotlin all check |
| `pc/` | The PC app, a Rust workspace: `core/` the brains (no Windows code, no window), `obs/` the OBS client and the stand-in OBS, `apps/` other apps through their local APIs (vMix, Streamlabs Desktop) with stand-ins, `link/` the encrypted phone link, `system/` the Windows parts (the only `unsafe`), `app/` the engine that starts everything (tested without a window) and the Slint window. Rust's version is pinned in `rust-toolchain.toml` |
| `phone/` | The phone app, Kotlin with Gradle: `shared/` the link and the screens (Android now, iPhone later), `androidApp/` the Android app. Every version in `gradle/libs.versions.toml` |
| `site/` | The website, Astro and TypeScript: `src/pages/`, `src/styles/`, `scripts/prepare.mjs` (downloads, What's new from `docs/changelog.md`); `netlify.toml` at the top tells Netlify how to build it |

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
