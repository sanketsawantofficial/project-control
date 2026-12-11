<p align="center"><img src="site/public/logo.svg" alt="" width="72"></p>

<h1 align="center">The control deck for OBS Studio</h1>

<p align="center">A spare Android phone becomes a deck of keys for streaming and work, with a safety net that catches mistakes (talking while muted, the wrong scene) before viewers do. Works with OBS Studio. Free, no account. The product's name and version live in <code>product.toml</code>.</p>

<p align="center"><img src="docs/design/pc/home-live.jpg" alt="Home while live" width="440"> <img src="docs/design/pc/deck.jpg" alt="The Deck, keys lit by OBS" width="440"></p>

## What it does

- **A deck on your phone:** scenes, mute, clips, sounds, apps and shortcuts as big keys. A key shows a state only after OBS confirms it.
- **Safety, free forever:** **Panic** hides everything in one tap (and Undo brings it back), **Mic Guard** warns when you talk while muted or your mic goes silent, and **the check** before going live catches what's missing.
- **Pages and tabs:** your own pages, with Sounds and Chat beside them (Twitch, YouTube and Kick), in the order you choose.
- **For work too:** meeting keys, snippets, a focus timer and a desk sign.
- **Looks:** Midnight, Graphite, Deep sea, Daylight (light) and Neon Coast, with your own accent. Phones can follow the PC's look.
- **Light on old hardware:** the PC window draws without the graphics card, so the game and OBS keep it.

## The three apps

| App | Built with | Folder |
| --- | --- | --- |
| PC app (Windows 10 and 11) | Rust and Slint | [`pc/`](pc) |
| Phone app (Android 6 and newer) | Kotlin and Compose Multiplatform | [`phone/`](phone) |
| Download website | TypeScript and Astro | [`site/`](site) |

The phone and the PC talk over an encrypted link on your home Wi-Fi; the phone trusts only the PC it paired with. Where everything lives: [docs/code-structure.md](docs/code-structure.md). How it works: [docs/rebuild-architecture.md](docs/rebuild-architecture.md). How it looks: [docs/design/system.md](docs/design/system.md), the style guide for all three.

## Privacy

- No account. No tracking, on the website or in the apps.
- Audio, video, chat and files never leave your PC and phone.
- Mic Guard reads a sound level only. Nothing is recorded.
- If the app stops, OBS and your stream carry on.

## Where things stand

The short version: [docs/status.md](docs/status.md). How to try it on a laptop and phone: [docs/try-the-app.md](docs/try-the-app.md). Picking up the project? Start with [docs/HANDOFF.md](docs/HANDOFF.md) and [CLAUDE.md](CLAUDE.md).

## How work flows

| Branch | What it is |
| --- | --- |
| `main` | What people download. Each merge builds the "Latest test build" release, and the website serves it |
| `develop` | The working branch. Only `develop` merges into `main`, in batches, with `VERSION` raised |
| `module/…`, `feature/…`, `theme/…` | One piece of work, started from `develop`, merged back into `develop` by pull request, then deleted |

## Checks

Run all of them before pushing; GitHub runs them again on pull requests into `main`.

```bash
cd pc && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
```

```bash
gradle -p phone :shared:jvmTest :androidApp:assembleRelease
```

```bash
cd site && npm ci && npm run check && npm run build
```

```bash
npm test
```

`npm test` (at the top, Node 22, no packages) checks the docs and that the three apps agree with each other: colours, icons, the link's worked examples, a licence row for every package, and the product name in one place. It can't reach the internet.

## Licences

Every part the apps are built from, and its licence: [docs/legal-checklist.md](docs/legal-checklist.md), and the website's licences page. The PC window is made with [Slint](https://slint.dev) under its Royalty-free licence.
