<p align="center"><img src="site/public/logo.svg" alt="" width="72"></p>

<h1 align="center">The control deck for OBS Studio</h1>

<p align="center">A spare Android phone becomes a deck of keys for streaming and work, with a safety net that catches mistakes (talking while muted, the wrong scene) before viewers do. Works with OBS Studio. The product's name lives in <code>product.toml</code>.</p>

<p align="center"><img src="docs/design/pc/home-live.jpg" alt="Home while live" width="440"> <img src="docs/design/pc/deck.jpg" alt="The Deck, keys lit by OBS" width="440"></p>

## The three apps

| App | Built with | Folder |
| --- | --- | --- |
| PC app (Windows) | Rust and Slint | [`pc/`](pc) |
| Phone app (Android 6 and newer) | Kotlin and Compose Multiplatform | [`phone/`](phone) |
| Download website | TypeScript and Astro | [`site/`](site) |

The phone and the PC talk over an encrypted link on your home Wi-Fi; the phone trusts only the PC it paired with. How they work: [docs/rebuild-architecture.md](docs/rebuild-architecture.md).

## Privacy

- No account. No tracking, on the website or in the apps.
- Audio, video, chat and files never leave your PC and phone.
- Mic Guard reads a sound level only. Nothing is recorded.
- If the app stops, OBS and your stream carry on.

## Where things stand

The short version: [docs/status.md](docs/status.md). Picking up the project? Start with [docs/HANDOFF.md](docs/HANDOFF.md) and [CLAUDE.md](CLAUDE.md).

## Checks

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
python -m pytest && ruff check . && ruff format --check .
```

The Python tests check the docs and that the three apps agree with each other.
