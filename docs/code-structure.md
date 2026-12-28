# How the code is laid out

Three apps, three folders, and a few shared helpers. How the parts talk to each other (the encrypted link, pairing, the messages) is in [rebuild-architecture.md](rebuild-architecture.md); the rules for the code are in [rebuild.md](rebuild.md).

| Folder | What it is | Language |
| --- | --- | --- |
| `pc/` | The PC app for Windows | Rust, with Slint for the window |
| `phone/` | The phone app (Android now, iPhone later) | Kotlin, with Compose Multiplatform |
| `site/` | The download website | TypeScript, with Astro |
| `installer/` | `pc-setup.iss`, which makes the PC app's Setup.exe | Inno Setup |
| `scripts/` | The name and version for every build, the version check, the app pictures, the link's worked examples, rounding icon corners (`round-icons.mjs`), cloud-session setup | JavaScript (Node), shell |
| `tests/` | Checks of the docs and of what the three apps share (`npm test`); `tests/vectors/` holds worked examples Node, Rust and Kotlin all check | JavaScript (Node) |
| `spikes/` | `RESULTS.md`: what was measured on the owner's laptop and phone | |
| `docs/` | Plans, decisions, the style guide (`design/system.md`), the app pictures (`design/pc`, `design/phone`) | Markdown |

## The PC app: `pc/`

A Rust workspace. Each crate has one job, and only `system` touches Windows.

| Crate | What it does |
| --- | --- |
| `core` | The brains: decks, keys and actions (`actions/table.rs` is the list; `actions/old.rs` holds those that left it and still work in older decks), Mic Guard, the check before going live, routines, sounds, looks, the hub that talks to phones (`hub.rs`: its state and who answers what; `hub/`: sounds, Mic Guard, the show, keys, and what a phone is told). No window, no Windows code |
| `obs` | A small OBS Studio client (obs-websocket v5) and FakeObs, the stand-in OBS every test uses |
| `apps` | Other apps a key controls through their own local API (plan 9.6, 9.7): `Connection` (where an app is, from the PC's settings only, this PC or the home network), one module per app (its requests and answers), `http` and `ws` (the two ways in, with a time limit), and `fake` (a stand-in for each app on 127.0.0.1). A new app is one module, one row in `APPS`, one pack of actions, and a stand-in |
| `link` | The encrypted link to phones: certificates, pairing, signing and numbering every message |
| `system` | Windows: audio, keys, tray, file picker, floating windows. The only `unsafe` code, each part behind a small interface with a fake |
| `app` | Starts everything (`engine.rs`, tested without a window; `engine/`: OBS, phones, sounds, the evening, files, and what goes on around the deck), the ready decks (`gallery/*.json`, plan 9.3) and draws the window (`ui/*.slint`, colours and sizes in `ui/theme.slint`, text roles and shared parts in `ui/parts.slint`; the window itself in `ui/app.slint`, with its top bar, questions, setup and Ctrl+K each in a file) |

## The phone app: `phone/`

- `shared/src/commonMain`: the link, the messages and every screen (`ui/`). Colours in `ui/Midnight.kt`, sizes and corner shapes in `ui/Tokens.kt`, text roles in `ui/TextRole.kt`.
- `shared/src/jvmAndroidMain`: code for Android and the desktop tests (chat clients).
- `androidApp/`: the Android shell: the activity, the service that keeps the link open, widgets and tiles.
- Every library version is in `gradle/libs.versions.toml`.

## The website: `site/`

- `src/pages/`: the pages, built ahead of time, sharing `src/components/` (`PageHead`, `Top`, `Foot`, `Brand`); `src/docs/` the help pages and `src/legal/` the privacy policy, terms and licences, all in Markdown.
- `public/`: `design.css` (the fonts and tokens), `site.css` and `site.js` (every page), `home.css` and `home.js` (the moving home page), pictures and the Slint badge.
- `src/lib/actions.ts` and `templates.ts`: the numbers, keys and decks the pages show, read from `tests/vectors/`, which the PC app's tests keep true.
- `public/sw.js` and `public/offline.js`: the website as an app (install, offline, moving on to a new version). `scripts/offline.mjs` writes the list of files to keep into `sw.js` after each build; `npm run walk` tries it all in a real Chrome.
- `public/theme.js`: light or dark and movement on or off, by the device's setting or the visitor's choice. `npm run layout` (`scripts/layout-walk.mjs`) opens every page in a real Chrome at laptop and phone sizes, with movement on and off, and fails when words lie over words; on the home page also when a word can't be read, in both looks with the lamp on and off.
- `scripts/prepare.mjs` fetches the latest downloads' details and writes What's new from `docs/changelog.md`.

## Builds: `.github/workflows/`

| Workflow | When | What |
| --- | --- | --- |
| `checks.yml` | Pull requests into `main` | The repo's checks: `npm test` (Node, no packages) |
| `apps.yml` | Pull requests into `main` | Builds and tests the PC app, the phone app and the website |
| `version.yml` | Pull requests into `main` | Fails unless `VERSION` in `product.toml` went up |
| `builds.yml` | Every change to `main` | Builds Setup.exe and the Android app and replaces the "Latest test build" release, which the website serves |

## Rules of the road

- **Names users see** come from `product.toml` (`APP_NAME`). Never type the product name in code.
- **Colours, corners, spacing and motion** come from the tokens in the style guide ([design/system.md](design/system.md)); never a raw value in a screen.
- **Windows-only code** sits behind an interface with a fake, so every test runs on Linux.
- **OBS code** is tested against FakeObs; a new OBS request is taught to FakeObs first.
- **Comments** say why, not what.
- **Words** follow the voice table in [brand.md](brand.md): plain, short, and saying what happens.
